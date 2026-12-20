#![forbid(unsafe_code)]

use borno_linux::{
    convert, Action, Focus, InputContext, KeyAction, KeyEvent, Layout, Modifiers, Update,
};
use std::io::{self, BufRead, Read, Write};

const HELP: &str = "Borno Linux: offline Bangla input engine
Usage:
  borno [convert] [--layout NAME] [--] [TEXT ...]
  borno replay [--layout NAME]
  borno --help | --version
Layouts: borno (default), avro, khipro, national, probhat, latin.
Convert reads UTF-8 stdin if no text arguments are supplied.
Replay reads tab-separated synthetic events from stdin. See README.md.
";
const CONVERT_LINE_LIMIT: usize = 8 * 1024 * 1024;
const REPLAY_LINE_LIMIT: usize = 4096;

fn main() {
    if let Err(error) = run() {
        if error.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("borno: {error}");
            std::process::exit(1);
        }
    }
}

fn run() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| invalid("arguments must be UTF-8"))
        })
        .collect::<Result<_, _>>()?;
    let mut args = args.iter().map(String::as_str).peekable();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    if matches!(args.peek(), Some(&"--help" | &"-h")) {
        return output.write_all(HELP.as_bytes());
    }
    if args.peek() == Some(&"--version") {
        return writeln!(output, "Borno Linux {}", env!("CARGO_PKG_VERSION"));
    }
    let replay = args.peek() == Some(&"replay");
    if replay || args.peek() == Some(&"convert") {
        args.next();
    }
    let layout = if args.peek() == Some(&"--layout") {
        args.next();
        args.next()
            .ok_or_else(|| invalid("--layout requires a name"))?
            .parse()
            .map_err(|_| invalid("unknown layout; see --help"))?
    } else {
        Layout::Borno
    };
    let stdin = io::stdin();
    if replay {
        if args.next().is_some() {
            return Err(invalid(
                "replay only accepts --layout; provide events on stdin",
            ));
        }
        return replay_stream(layout, stdin.lock(), output);
    }
    if args.peek() == Some(&"--") {
        args.next();
    } else if args.peek().is_some_and(|arg| arg.starts_with('-')) {
        return Err(invalid("unknown option; see --help or put -- before text"));
    }
    let text: Vec<_> = args.collect();
    if text.is_empty() {
        let mut input = stdin.lock();
        let mut raw = Vec::new();
        while read_bounded_line(&mut input, &mut raw, CONVERT_LINE_LIMIT)? != 0 {
            let line = std::str::from_utf8(&raw).map_err(|_| invalid("stdin must be UTF-8"))?;
            output.write_all(convert(layout, line).as_bytes())?;
        }
        Ok(())
    } else {
        writeln!(output, "{}", convert(layout, &text.join(" ")))
    }
}

fn read_bounded_line(
    input: &mut impl BufRead,
    raw: &mut Vec<u8>,
    limit: usize,
) -> io::Result<usize> {
    raw.clear();
    let count = input.take((limit + 1) as u64).read_until(b'\n', raw)?;
    if count > limit {
        return Err(invalid("input line exceeds the size limit"));
    }
    Ok(count)
}

fn replay_stream(
    layout: Layout,
    mut input: impl BufRead,
    mut output: impl Write,
) -> io::Result<()> {
    let mut context = InputContext::new(layout);
    let mut raw = Vec::new();
    let mut line_number = 0usize;
    while read_bounded_line(&mut input, &mut raw, REPLAY_LINE_LIMIT)? != 0 {
        line_number = line_number.saturating_add(1);
        let line = std::str::from_utf8(&raw).map_err(|_| invalid("replay input must be UTF-8"))?;
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let update = replay_event(&mut context, line).map_err(|problem| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("line {line_number}: {problem}"),
            )
        })?;
        let (action, text) = match &update.action {
            Action::None => ("none", ""),
            Action::Preedit(text) => ("preedit", text.as_str()),
            Action::ClearPreedit => ("clear", ""),
            Action::Commit(text) => ("commit", text.as_str()),
        };
        let route = if update.consumed { "consumed" } else { "pass" };
        write!(output, "{}\t{route}\t{action}\t", update.revision)?;
        write_quoted(&mut output, text)?;
    }
    Ok(())
}

// A UTF-8 JSON string, rather than Rust Debug output (which can escape
// Bengali combining marks as Rust-only backslash-u braces).
fn write_quoted(output: &mut impl Write, text: &str) -> io::Result<()> {
    output.write_all(b"\"")?;
    for ch in text.chars() {
        match ch {
            '"' => output.write_all(b"\\\"")?,
            '\\' => output.write_all(b"\\\\")?,
            '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' => write!(output, "\\u{:04x}", u32::from(ch))?,
            _ => output.write_all(ch.encode_utf8(&mut [0; 4]).as_bytes())?,
        }
    }
    output.write_all(b"\"\n")
}

fn replay_event(context: &mut InputContext, line: &str) -> Result<Update, &'static str> {
    let (command, rest) = line.split_once('\t').unwrap_or((line, ""));
    match command {
        "focus" => {
            let focus = match rest {
                "editable" => Focus::Editable,
                "inactive" => Focus::Inactive,
                "protected" => Focus::Protected,
                _ => return Err("focus needs editable, inactive or protected"),
            };
            Ok(context.set_focus(focus))
        }
        "layout" => {
            let layout = rest.parse().map_err(|_| "unknown layout; see --help")?;
            Ok(context.set_layout(layout))
        }
        "commit" if rest.is_empty() => Ok(context.commit()),
        "cancel" if rest.is_empty() => Ok(context.cancel()),
        "reset" if rest.is_empty() => Ok(context.host_reset()),
        "text" if !rest.is_empty() => Ok(context.handle(KeyEvent {
            evdev_code: None,
            text: Some(rest),
            action: KeyAction::Press,
            modifiers: Modifiers::default(),
        })),
        "press" | "repeat" | "release" => {
            let mut fields = rest.splitn(3, '\t');
            let code = fields
                .next()
                .and_then(|value| value.parse::<u16>().ok())
                .ok_or("expected an evdev integer code")?;
            let mods = match fields.next() {
                Some("-") => Modifiers::default(),
                Some("shift") => Modifiers {
                    shift: true,
                    ..Modifiers::default()
                },
                Some("level3") => Modifiers {
                    level_three: true,
                    ..Modifiers::default()
                },
                Some("shift+level3") => Modifiers {
                    shift: true,
                    level_three: true,
                    shortcut: false,
                },
                Some("shortcut") => Modifiers {
                    shortcut: true,
                    ..Modifiers::default()
                },
                _ => return Err("use -, shift, level3, shift+level3 or shortcut for modifiers"),
            };
            Ok(context.handle(KeyEvent {
                evdev_code: Some(code),
                text: fields.next().filter(|text| !text.is_empty()),
                action: match command {
                    "repeat" => KeyAction::Repeat,
                    "release" => KeyAction::Release,
                    _ => KeyAction::Press,
                },
                modifiers: mods,
            }))
        }
        _ => Err("invalid event; see replay in README.md"),
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

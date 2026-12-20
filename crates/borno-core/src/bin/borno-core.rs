use borno_core::{transliterate_with_profile, Profile};
use std::io::{self, Read, Write};

const HELP: &str = "Usage: borno-core [--layout borno|avro|khipro|national|probhat|latin | --host-keys | --literal] [--] [TEXT ...]\n\
                    Without TEXT, reads UTF-8 from standard input.\n\
                    Default: standalone Borno rules. Use --literal for unchanged text.\n";

enum Mode {
    Phonetic(Profile),
    Literal,
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let mode = match args.peek().map(String::as_str) {
        Some("--help" | "-h") => {
            io::stdout().write_all(HELP.as_bytes())?;
            return Ok(());
        }
        Some("--host-keys") => {
            args.next();
            Mode::Phonetic(Profile::HostKeys)
        }
        Some("--literal") => {
            args.next();
            Mode::Literal
        }
        Some("--layout") => {
            args.next();
            let profile = match args.next().as_deref() {
                Some("borno") => Profile::Borno,
                Some("avro") => Profile::Avro,
                Some("khipro") => Profile::KhiproClassic,
                Some("national") => Profile::National,
                Some("probhat") => Profile::Probhat,
                Some("latin") => Profile::Latin,
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "unknown or missing layout",
                    ))
                }
            };
            Mode::Phonetic(profile)
        }
        Some(option) if option.starts_with("--") && option != "--" => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unknown option; see --help",
            ));
        }
        _ => Mode::Phonetic(Profile::Borno),
    };
    if args.peek().map(String::as_str) == Some("--") {
        args.next();
    }
    let args: Vec<_> = args.collect();
    let from_stdin = args.is_empty();
    let input = if from_stdin {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input)?;
        input
    } else {
        args.join(" ")
    };
    let output = match mode {
        Mode::Phonetic(profile) => transliterate_with_profile(&input, profile),
        Mode::Literal => input,
    };
    let mut out = io::stdout().lock();
    out.write_all(output.as_bytes())?;
    if !from_stdin {
        out.write_all(b"\n")?;
    }
    Ok(())
}

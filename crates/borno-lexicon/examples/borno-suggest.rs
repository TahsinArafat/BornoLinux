//! Development demo. Use synthetic examples only; arguments can be in history.
use borno_core::{Event, Profile, Session, MAX_TOKENS};
use borno_lexicon::{
    MatchKind, Query, QueryGate, QueryId, Submit, SuggestionWorker, SEED_REVISION,
};
use std::{
    io::{self, Write},
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

fn demo(args: &[String]) -> io::Result<()> {
    let mut output = io::stdout().lock();
    let mut session = Session::new(Profile::Borno);
    let mut worker = SuggestionWorker::start_seed().ok();
    let mut gate = QueryGate::default();
    for raw in args {
        let mut marked = String::new();
        let mut revision = 0;
        for (i, _) in raw.bytes().enumerate() {
            let edit = session.step(Event::Text(&raw[i..i + 1]));
            marked = edit.text;
            revision = edit.revision;
        }
        writeln!(output, "{raw} -> {marked}")?;
        output.flush()?;
        let id = QueryId {
            session: 1,
            activation: 1,
            composition: revision,
            lexicon: SEED_REVISION,
            settings: 1,
        };
        let mut displayed = false;
        if let Some(worker) = &mut worker {
            gate.expect(id);
            let deadline = Instant::now() + Duration::from_secs(2);
            while let Ok(snapshot) = Query::new(id, raw, &marked) {
                match worker.try_submit(snapshot) {
                    Submit::Queued => {
                        while !worker.is_closed() && Instant::now() < deadline {
                            if let Some(result) = worker.try_take().filter(|r| gate.accepts(r)) {
                                for (i, option) in result.options().iter().enumerate() {
                                    let kind = match option.kind {
                                        MatchKind::Literal => "typed",
                                        MatchKind::ExactReading => "spelling",
                                        MatchKind::Completion => "completion",
                                        MatchKind::WrittenPrefix => "spelling-prefix",
                                    };
                                    writeln!(output, "  {}. {} ({kind})", i + 1, option.text)?;
                                }
                                displayed = true;
                                break;
                            }
                            thread::sleep(Duration::from_micros(100));
                        }
                        break;
                    }
                    Submit::Busy if Instant::now() < deadline => {
                        thread::sleep(Duration::from_micros(100))
                    }
                    _ => break,
                }
            }
            worker.invalidate();
        }
        if !displayed {
            writeln!(output, "  No suggestions; typed text unchanged.")?;
        }
        gate.invalidate();
        let _ = session.step(Event::Enter);
    }
    output.flush()
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().unwrap_or_default())
        .collect();
    if args.is_empty()
        || args.iter().any(|s| {
            s.is_empty() || s.len() > MAX_TOKENS || !s.bytes().all(|b| b.is_ascii_alphabetic())
        })
    {
        eprintln!("Pass one or more synthetic ASCII phonetic words, e.g. bhalo bangla shomoy");
        return ExitCode::from(2);
    }
    match demo(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Could not display the demo: {error}");
            ExitCode::FAILURE
        }
    }
}

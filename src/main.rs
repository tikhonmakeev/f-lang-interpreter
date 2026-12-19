use f28::{lex, parse};
use std::io::{self, Write};
use std::process::ExitCode;
use std::{env, fs, path::Path};

fn execute(mode: &str, source: &str, out: &mut impl Write) -> Result<(), String> {
    match mode {
        "lex" => {
            for token in lex(source).map_err(|e| e.to_string())? {
                writeln!(out, "{token}").map_err(|e| e.to_string())?;
            }
            Ok(())
        }
        _ => {
            let program = parse(source).map_err(|e| e.to_string())?;
            match mode {
                "parse" => write!(out, "{program}"),
                "check" => {
                    program.check().map_err(|e| e.to_string())?;
                    writeln!(out, "OK")
                }
                "opt" => write!(out, "{}", program.optimize().map_err(|e| e.to_string())?),
                _ => {
                    let tree = program.optimize().map_err(|e| e.to_string())?;
                    let mut status = Ok(());
                    tree.run(|line| {
                        if status.is_ok() {
                            status = writeln!(out, "{line}");
                        }
                    })
                    .map_err(|e| e.to_string())?;
                    status
                }
            }
            .map_err(|e| e.to_string())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let mode = args.first().and_then(|a| a.to_str()).unwrap_or_default();
    if args.len() != 2 || !matches!(mode, "lex" | "parse" | "check" | "opt" | "run") {
        eprintln!("F error: Usage: f28 <lex|parse|check|opt|run> <file.f>");
        return ExitCode::from(2);
    }
    let path = Path::new(&args[1]);
    let Ok(source) = fs::read_to_string(path) else {
        eprintln!("F error: cannot read {}", path.display());
        return ExitCode::FAILURE;
    };
    if let Err(message) = execute(mode, &source, &mut io::stdout().lock()) {
        for line in message.lines() {
            eprintln!("F error: {line}");
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

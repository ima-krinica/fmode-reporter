mod mode;
mod report;

use mode::Mode;
use std::process::ExitCode;

const USAGE: &str = "usage: fmode <mode> [--check <expected>] [--format octal|symbolic|table]";

struct Args {
    mode: String,
    check: Option<String>,
    format: String,
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut mode: Option<String> = None;
    let mut check: Option<String> = None;
    let mut format = String::from("table");
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--check" => {
                i += 1;
                let value = argv
                    .get(i)
                    .ok_or_else(|| format!("--check needs a value\n{USAGE}"))?;
                check = Some(value.clone());
            }
            "--format" => {
                i += 1;
                let value = argv
                    .get(i)
                    .ok_or_else(|| format!("--format needs a value\n{USAGE}"))?;
                if !matches!(value.as_str(), "octal" | "symbolic" | "table") {
                    return Err(format!("unknown format `{value}`\n{USAGE}"));
                }
                format = value.clone();
            }
            flag if flag.starts_with("--") => {
                return Err(format!("unknown flag `{flag}`\n{USAGE}"));
            }
            value => {
                if mode.replace(value.to_string()).is_some() {
                    return Err(format!("mode given twice\n{USAGE}"));
                }
            }
        }
        i += 1;
    }
    let mode = mode.ok_or_else(|| format!("missing mode\n{USAGE}"))?;
    Ok(Args { mode, check, format })
}

fn parse_mode(input: &str) -> Result<Mode, String> {
    let looks_octal = input.starts_with("0o") || input.chars().all(|c| c.is_ascii_digit());
    let parsed = if looks_octal {
        Mode::parse_octal(input)
    } else {
        Mode::parse_symbolic(input)
    };
    parsed.map_err(|e| format!("{}: {}", e.input, e.reason))
}

fn run(args: &Args) -> Result<u8, String> {
    let mode = parse_mode(&args.mode)?;
    if let Some(expected) = &args.check {
        let want = parse_mode(expected)?;
        if want.bits() != mode.bits() {
            println!(
                "mismatch: {} is {}, expected {}",
                args.mode,
                mode.to_octal(),
                want.to_octal()
            );
            return Ok(1);
        }
        println!("ok: {} matches {}", mode.to_octal(), expected);
        return Ok(0);
    }
    match args.format.as_str() {
        "octal" => println!("{}", mode.to_octal()),
        "symbolic" => println!("{}", mode.to_symbolic()),
        _ => print!("{}", report::render(mode)),
    }
    Ok(0)
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&argv) {
        Ok(args) => match run(&args) {
            Ok(code) => ExitCode::from(code),
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(2)
            }
        },
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

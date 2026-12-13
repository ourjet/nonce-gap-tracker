use std::env;
use std::fs;
use std::process::ExitCode;

use nonce_tracker::error::NonceError;
use nonce_tracker::{parse_log, report};

const USAGE: &str = "usage: nonces <log.jsonl> --address <0x...>";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("nonces: {}", err);
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<u8, NonceError> {
    let mut path: Option<String> = None;
    let mut address: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--address" => {
                index += 1;
                address = args.get(index).cloned();
            }
            "--help" | "-h" => {
                println!("{}", USAGE);
                return Ok(0);
            }
            other if other.starts_with('-') => {
                return Err(NonceError::Usage(format!("unknown flag `{}`", other)));
            }
            other => path = Some(other.to_string()),
        }
        index += 1;
    }

    let path = path.ok_or_else(|| NonceError::Usage(USAGE.to_string()))?;
    let address =
        address.ok_or_else(|| NonceError::Usage("--address is required".to_string()))?;

    let text = fs::read_to_string(&path)
        .map_err(|err| NonceError::Usage(format!("{}: {}", path, err)))?;
    let records = parse_log(&text)?;
    let result = report(&records, &address)?;

    println!("address {}: {} record(s)", result.address, result.accepted);
    if result.is_clean() {
        println!("nonces contiguous, no gaps");
        return Ok(0);
    }

    for gap in &result.gaps {
        println!(
            "gap after {}: {} missing nonce(s) before {}",
            gap.after,
            gap.next - gap.after - 1,
            gap.next
        );
    }
    println!(
        "{} gap(s), {} missing nonce(s)",
        result.gaps.len(),
        result.gap_total()
    );
    Ok(1)
}

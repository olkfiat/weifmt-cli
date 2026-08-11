use std::env;
use std::io::{self, Read};
use std::process::ExitCode;

use weifmt::{convert, format_ether, parse_amount, split_record, FmtError};

const HELP: &str = "usage: weifmt <amount> [--unit <name>]
       weifmt --csv < rows.csv

units: wei, kwei, mwei, gwei, ether (default ether)

examples:
  weifmt 1234500000000000000
  weifmt 1500000000 --unit gwei
  echo 'alice,1000000000000000000' | weifmt --csv
";

fn explain(err: FmtError) -> String {
    match err {
        FmtError::Empty => "empty amount".to_string(),
        FmtError::NotNumeric => "amount is not a plain integer".to_string(),
        FmtError::Overflow => "amount does not fit in u128".to_string(),
        FmtError::UnknownUnit => "unknown unit".to_string(),
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut unit = String::from("ether");
    let mut csv = false;
    let mut amount: Option<String> = None;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print!("{}", HELP);
                return Ok(());
            }
            "--csv" => {
                csv = true;
                i += 1;
            }
            "--unit" => {
                let value = args.get(i + 1).ok_or("--unit needs a value")?;
                unit = value.clone();
                i += 2;
            }
            other => {
                if amount.is_some() {
                    return Err(format!("unexpected argument: {}", other));
                }
                amount = Some(other.to_string());
                i += 1;
            }
        }
    }

    if csv {
        return run_csv(&unit);
    }

    let raw = amount.ok_or("missing amount")?;
    let text = convert(&raw, &unit).map_err(explain)?;
    println!("{}", text);
    Ok(())
}

fn run_csv(unit: &str) -> Result<(), String> {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| err.to_string())?;

    for (number, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields = split_record(line);
        let (label, raw) = match fields.as_slice() {
            [label, raw] => (label.as_str(), raw.as_str()),
            _ => return Err(format!("row {}: expected label,amount", number + 1)),
        };
        let value = parse_amount(raw)
            .map_err(|err| format!("row {}: {}", number + 1, explain(err)))?;
        let text = if unit == "ether" {
            format_ether(value)
        } else {
            convert(raw, unit).map_err(|err| format!("row {}: {}", number + 1, explain(err)))?
        };
        println!("{},{}", label, text);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("weifmt: {}", message);
            ExitCode::from(2)
        }
    }
}

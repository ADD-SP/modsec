use std::env;
use std::process::ExitCode;

use modsec_rule_generator::Generator;

fn usage() -> &'static str {
    "Usage: modsec-rule-generator <seed-u64> <count> [invalid-every]\nWrites one self-delimited rule/request case per batch record to stdout."
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 || args.len() > 3 {
        return Err(usage().to_owned());
    }
    let seed = args[0]
        .parse::<u64>()
        .map_err(|_| "seed must be an unsigned 64-bit integer".to_owned())?;
    let count = args[1]
        .parse::<usize>()
        .map_err(|_| "count must be a nonnegative integer".to_owned())?;
    let invalid_every = if args.len() == 3 {
        args[2]
            .parse::<usize>()
            .map_err(|_| "invalid-every must be a nonnegative integer".to_owned())?
    } else {
        0
    };
    let cases = Generator::new(seed).batch(count, invalid_every);
    for case in cases {
        println!(
            "=== CASE {} invalid={} ===",
            case.index, case.mutated_invalid
        );
        print!("{}", case.rule);
        println!("--- SYNTHETIC REQUEST ---\n{}", case.transaction);
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

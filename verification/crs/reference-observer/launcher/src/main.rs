use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    match Command::new(env!("OBSERVER_BIN"))
        .args(std::env::args_os().skip(1))
        .status()
    {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(error) => {
            eprintln!("unable to start reference observer: {error}");
            ExitCode::FAILURE
        }
    }
}

//! Inert load-only numeric grammar comparison; no destinations or transactions.
use modsec::Engine;

fn main() {
    for value in [
        "1", "03", "12", "13", "17", "42", "99", "256", "300", "00013", "00256", "+3", "-1",
        "apple", "3.0", "\"3\"", "",
    ] {
        let input = format!("SecDebugLogLevel {value}\n");
        match Engine.load(&input) {
            Ok(rules) => println!("[{value}] accepted {}", rules.debug_log_level()),
            Err(error) => println!("[{value}] rejected {:?}", error.kind()),
        }
    }
}

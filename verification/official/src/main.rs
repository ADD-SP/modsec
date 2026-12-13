use std::io::{self, BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        match line {
            Ok(input) => println!("{{\"error\":\"adapter_not_ready\",\"raw\":{}}}",
                serde_json::to_string(&input).unwrap_or_else(|_| "null".to_owned())),
            Err(_) => break,
        }
    }
}

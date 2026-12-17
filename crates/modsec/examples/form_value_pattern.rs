//! Offline ordinary form-value compatibility observations.
#[path = "../../../verification/form-value-pattern/client.rs"]
mod client;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("expected fruit rules")?;
    print!("{}", client::observe(&std::fs::read_to_string(path)?)?);
    Ok(())
}

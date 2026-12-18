//! Offline public-API client for ordinary chain member message and TX observations.
#[path = "chain_member_context/client.rs"]
mod client;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(
        args.get(1)
            .ok_or("usage: chain_member_context RULES MODE")?,
    )?;
    let mode = args.get(2).ok_or("missing mode: none or observer")?;
    if !matches!(mode.as_str(), "none" | "observer") {
        return Err("mode must be none or observer".into());
    }
    let (output, host) = client::observe(&source, mode == "observer")?;
    print!("{output}");
    eprint!("{host}");
    Ok(())
}

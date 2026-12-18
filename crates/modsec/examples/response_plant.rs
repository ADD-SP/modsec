#[path = "../../../verification/response-plant/rust_client.rs"]
mod client;
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&args[1]).unwrap();
    let input = std::fs::read_to_string(&args[2]).unwrap();
    print!("{}", client::replay(&source, &input));
}

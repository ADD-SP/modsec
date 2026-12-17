use modsec::Engine;
fn main() {
    let source = std::fs::read_to_string("/tmp/t1954/unknown.conf").unwrap();
    match Engine.load(&source) {
        Ok(_) => println!("LOAD ok"),
        Err(error) => println!("LOAD error {error}"),
    }
}

fn main() {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path).unwrap();
        match modsec::Engine.load(&source) {
            Ok(_) => println!("{path} accepted"),
            Err(e) => println!("{path} rejected: {e}"),
        }
    }
}

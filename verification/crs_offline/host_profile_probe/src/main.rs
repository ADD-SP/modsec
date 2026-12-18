use modsec::Engine;
use std::path::PathBuf;

fn main() {
    let path = std::env::args_os().nth(1).map(PathBuf::from).expect("path argument");
    match Engine::default().load_file(path) {
        Ok(_) => println!("load_result=success"),
        Err(error) => {
            println!("load_result=rejected\nfirst_rejection={error}");
            std::process::exit(1);
        }
    }
}

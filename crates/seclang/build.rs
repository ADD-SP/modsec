fn main() {
    lalrpop::process_root().expect("LALRPOP grammar generation failed");
}

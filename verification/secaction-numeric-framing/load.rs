use modsec::Engine;
fn main() {
 let source = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
 match Engine.load(&source) {
 Ok(_) => println!("accepted"),
 Err(e) => println!("rejected kind={:?} line={} id_cause={} action_list_cause={} display={}",e.kind(),e.line(),e.rule_id_cause().is_some(),e.action_list_cause().is_some(),e),
 }
}

use modsec::Engine;
fn main(){let p=std::env::args().nth(1).unwrap(); for parts in ["AZ","ACEZ"] {let text=std::fs::read_to_string(format!("{p}/fixtures/{parts}.conf")).unwrap();match Engine.load(&text){Ok(_)=>println!("load {parts} accepted"),Err(e)=>println!("load {parts} rejected {e:?}")}}}

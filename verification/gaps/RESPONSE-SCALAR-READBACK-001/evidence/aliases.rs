use modsec::Engine;
fn main(){for name in ["STATUS","STATUS_LINE"] {let text=std::fs::read_to_string(format!("/tmp/t1673/evidence/{name}.conf")).unwrap();println!("{name} {:?}",Engine.load(&text).map(|_|()));}}

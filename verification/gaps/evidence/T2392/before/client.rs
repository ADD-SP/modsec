use modsec::{Engine,Header,Request};
use std::{fs,error::Error};
fn hex(v:&[u8])->String{v.iter().map(|b|format!("{b:02x}")).collect()}
fn main()->Result<(),Box<dyn Error>>{
 let root=std::env::args().nth(1).ok_or("root")?;
 for case in fs::read_to_string(format!("{root}/cases.txt"))?.lines(){
 let (c,h)=case.split_once('\t').ok_or("case")?;
 let rules=Engine.load(&fs::read_to_string(format!("{root}/{c}.conf"))?)?;
 println!("LOAD\t{c}\t{h}\tOK");
 let inp=fs::read_to_string(format!("{root}/{h}.tsv"))?;
 let headers:Vec<_>=inp.lines().map(|l|{let(n,v)=l.split_once('\t').unwrap();Header{name:n.as_bytes(),value:v.as_bytes()}}).collect();
 for repeat in 0..3{
 let host=[Header{name:b"Host",value:b"orchard.invalid"}];
 let mut tx=rules.transaction(Request::with_uri(b"PATCH",b"/orchard/nectarine").with_protocol(b"1.1").with_headers(&host).with_response_headers(&headers));
 for phase in 1..=3{
 let r=match phase{1=>tx.process_request_headers()?,2=>tx.process_request_body()?,_=>tx.process_response_headers()?};
 println!("RETURN\t{c}\t{h}\t{repeat}\t{phase}\t{r:?}");
 for (i,m) in tx.messages().iter().enumerate(){println!("MSG\t{c}\t{h}\t{repeat}\t{phase}\t{i}\t{}\t{}\t{}\t{}",m.rule_id,hex(m.message.as_deref().unwrap_or("").as_bytes()),hex(m.logdata.as_deref().unwrap_or("").as_bytes()),m.tags.iter().map(|t|hex(t.as_bytes())).collect::<Vec<_>>().join(","));}
 for key in ["p1s3","p1s3n","p1s9","p1s9n"]{println!("TX\t{c}\t{h}\t{repeat}\t{phase}\t{key}\t{}",tx.tx_get(key)?.map(hex).unwrap_or("-".into()));}
 }
 }
 }
 Ok(())
}

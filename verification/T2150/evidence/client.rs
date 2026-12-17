use modsec::{Engine,Request};
use std::{fs,error::Error};
fn main()->Result<(),Box<dyn Error>> {
 let root=std::env::args().nth(1).ok_or("root")?;
 let inputs=fs::read_to_string(format!("{root}/inputs.tsv"))?;
 for case in fs::read_to_string(format!("{root}/cases.txt"))?.lines(){
 println!("CASE\t{case}");
 let rules=Engine.load(&fs::read_to_string(format!("{root}/{case}.conf"))?)?; println!("LOAD\tOK");
 for (i,line) in inputs.lines().enumerate(){let (method,uri)=line.split_once('\t').ok_or("input")?;
 println!("TX\t{i}\t{method}\t{uri}");
 let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),uri.as_bytes()).with_protocol(b"HTTP/1.1").with_response_status(200).with_response_protocol(b"HTTP/1.1"));
 println!("RETURN\tconnection\t{:?}",tx.process_connection()?);
 println!("RETURN\trequest_headers\t{:?}",tx.process_request_headers()?);
 println!("RETURN\trequest_body\t{:?}",tx.process_request_body()?);
 println!("RETURN\tresponse_headers\t{:?}",tx.process_response_headers()?);
 println!("RETURN\tresponse_body\t{:?}",tx.process_response_body()?);
 println!("RETURN\tlogging\t{:?}",tx.process_logging()?);
 for m in tx.messages(){println!("MSG\t{}\t{}",m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}
 }
 } Ok(())
}

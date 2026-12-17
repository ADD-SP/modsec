use modsec::{Engine,Header,Request};
use std::{env,fs};
fn snapshot(tx:&modsec::Transaction<'_, '_>){
 for key in ["counter","selected"] {print!(" {key}={}",tx.tx_get(key).unwrap().map(|v|String::from_utf8_lossy(v).into_owned()).unwrap_or("<none>".into()));}
 print!(" messages={}",tx.messages().len());for m in tx.messages(){print!(" [{}|{}]",m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""));}println!();
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=env::args().collect();let rules=Engine.load(&fs::read_to_string(&args[1])?)?;println!("load=accepted mode={}",args[3]);
 for line in fs::read_to_string(&args[2])?.lines(){let f:Vec<_>=line.split('\t').collect();let headers=[Header{name:b"Content-Type",value:b"text/plain"}];let mut tx=rules.transaction(Request::with_uri(f[1].as_bytes(),b"/fruit").with_protocol(b"HTTP/1.1").with_response_status(200).with_response_protocol(b"HTTP/1.1").with_response_headers(&headers));println!("case={} method={} body={}",f[0],f[1],f[2]);println!("p1={:?} p2={:?} p3={:?}",tx.process_request_headers(),tx.process_request_body(),tx.process_response_headers());println!("attach={:?}",tx.attach_response_body(f[2].as_bytes()));println!("p4={:?}",tx.process_response_body());snapshot(&tx);
 for i in 1..=4 {let opt=args[3]=="opt"&&i<=2;let result=if opt {tx.evaluate_logging()} else {tx.process_logging()}; print!("call={i} api={} result={result:?}",if opt {"evaluate_logging"}else{"process_logging"});snapshot(&tx);}
 if args[3]=="opt"{ print!("after-final-evaluation={:?}",tx.evaluate_logging());snapshot(&tx);}
 }
 Ok(())
}

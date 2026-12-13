//! Converts official regression JSON files into the v1 batch transport.
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};
use std::{env, fs, io::{self, BufRead}, path::Path};

#[derive(Debug)]
enum Ordered { Null, Bool(bool), Number(serde_json::Number), String(String), Seq(Vec<Ordered>), Obj(Vec<(String, Ordered)>) }
impl<'de> Deserialize<'de> for Ordered {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Ordered;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("a JSON value") }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Ordered,E> { Ok(Ordered::Null) }
            fn visit_bool<E: serde::de::Error>(self,v:bool)->Result<Ordered,E>{Ok(Ordered::Bool(v))}
            fn visit_i64<E: serde::de::Error>(self,v:i64)->Result<Ordered,E>{Ok(Ordered::Number(v.into()))}
            fn visit_u64<E: serde::de::Error>(self,v:u64)->Result<Ordered,E>{Ok(Ordered::Number(v.into()))}
            fn visit_f64<E: serde::de::Error>(self,v:f64)->Result<Ordered,E>{serde_json::Number::from_f64(v).map(Ordered::Number).ok_or_else(||E::custom("invalid number"))}
            fn visit_str<E: serde::de::Error>(self,v:&str)->Result<Ordered,E>{Ok(Ordered::String(v.into()))}
            fn visit_string<E: serde::de::Error>(self,v:String)->Result<Ordered,E>{Ok(Ordered::String(v))}
            fn visit_seq<A:SeqAccess<'de>>(self,mut a:A)->Result<Ordered,A::Error>{let mut v=Vec::new();while let Some(x)=a.next_element()?{v.push(x)}Ok(Ordered::Seq(v))}
            fn visit_map<A:MapAccess<'de>>(self,mut a:A)->Result<Ordered,A::Error>{let mut v=Vec::new();while let Some((k,x))=a.next_entry()?{v.push((k,x))}Ok(Ordered::Obj(v))}
        }
        d.deserialize_any(V)
    }
}
impl Ordered {
    fn get(&self, key:&str)->Option<&Ordered>{match self {Self::Obj(v)=>v.iter().rev().find(|(k,_)|k==key).map(|x|&x.1),_=>None}}
    fn str(&self)->Option<&str>{if let Self::String(s)=self{Some(s)}else{None}}
    fn arr(&self)->Option<&[Ordered]>{if let Self::Seq(v)=self{Some(v)}else{None}}
    fn json(&self)->Value { match self {Self::Null=>Value::Null,Self::Bool(x)=>json!(x),Self::Number(x)=>json!(x),Self::String(x)=>json!(x),Self::Seq(xs)=>Value::Array(xs.iter().map(Self::json).collect()),Self::Obj(xs)=>Value::Array(xs.iter().map(|(k,v)|json!([k,v.json()])).collect())} }
    fn strings(&self)->Vec<String>{self.arr().unwrap_or(&[]).iter().filter_map(|x|x.str().map(str::to_owned)).collect()}
    fn headers(&self)->Vec<[String;2]>{match self {Self::Obj(v)=>v.iter().map(|(k,x)|[k.clone(),x.str().unwrap_or("").to_owned()]).collect(),Self::Seq(v)=>v.iter().filter_map(|x|{let p=x.arr()?;Some([p.first()?.str()?.to_owned(),p.get(1)?.str()?.to_owned()])}).collect(),_=>vec![]}}
}
fn field<'a>(x:&'a Ordered, k:&str, default:Value)->Value{x.get(k).map(Ordered::json).unwrap_or(default)}
fn case(file:&str,n:usize,t:&Ordered,raw:&str)->Value {
 let req=t.get("request").unwrap_or(&Ordered::Null); let resp=t.get("response").unwrap_or(&Ordered::Null);
 let client=t.get("client").unwrap_or(&Ordered::Null);let server=t.get("server").unwrap_or(&Ordered::Null);
 let rules=t.get("rules").map(Ordered::strings).unwrap_or_default().join("\n");
 let mut cfg=rules;if !cfg.ends_with('\n'){cfg.push('\n')}
 let expected=t.get("expected").unwrap_or(&Ordered::Null);
 let assertions=match expected {Ordered::Obj(xs)=>xs.iter().map(|(key,v)|json!({"path":format!("expected.{key}"),"expected":v.json(),"reference":{"observed":null,"assertion":"pending"},"implementation":{"observed":null,"assertion":"pending"},"scope":if matches!(key.as_str(),"debug_log"|"error_log"|"audit_log"|"parser_error"){"internal_only"}else{"observable"},"compatibility":"pending"})).collect::<Vec<_>>(),_=>vec![]};
 let tx=json!({"client_ip":field(client,"ip",json!("127.0.0.1")),"client_port":field(client,"port",json!(12345)),"server_ip":field(server,"ip",json!("127.0.0.1")),"server_port":field(server,"port",json!(80)),"method":field(req,"method",json!("GET")),"uri":field(req,"uri",json!("/")),"version":field(req,"http_version",json!("1.1")),"request_headers":req.get("headers").map(Ordered::headers).unwrap_or_default(),"request_body":req.get("body").map(Ordered::strings).unwrap_or_default(),"status":field(resp,"status",json!(200)),"protocol":field(resp,"protocol",json!("HTTP/1.1")),"response_headers":resp.get("headers").map(Ordered::headers).unwrap_or_default(),"response_body":resp.get("body").map(Ordered::strings).unwrap_or_default(),"wait_ms":0});
 json!({"v":1,"id":format!("{file}#{n}"),"rules":cfg,"transactions":[tx],"original":{"test":t.json(),"source_file":file,"source_bytes":raw,"assertions":assertions},"ledger":{"reference":"pending","implementation":"pending","assertions":assertions,"note":"No engine execution is performed by this adapter; observations remain pending."}})
}
fn convert(path:&str, raw:&str)->Result<Vec<Value>,String>{let roots:Vec<Ordered>=serde_json::from_str(raw).map_err(|e|e.to_string())?;Ok(roots.iter().enumerate().map(|(i,t)|case(path,i,t,raw)).collect())}
fn main(){let args:Vec<String>=env::args().skip(1).collect();if !args.is_empty(){for name in args {match fs::read_to_string(&name).map_err(|e|e.to_string()).and_then(|s|convert(&name,&s)){Ok(cases)=>for c in cases{println!("{c}")},Err(e)=>eprintln!("{name}: {e}")}}}else{for line in io::stdin().lock().lines().map_while(Result::ok){let out=serde_json::from_str::<Value>(&line).ok().and_then(|v|v.get("file").and_then(Value::as_str).map(str::to_owned));if let Some(path)=out{match fs::read_to_string(&path).map_err(|e|e.to_string()).and_then(|s|convert(Path::new(&path).to_string_lossy().as_ref(),&s)){Ok(xs)=>for x in xs{println!("{x}")},Err(e)=>eprintln!("{path}: {e}")}}else{eprintln!("input line must be {{\"file\": path}}")}}}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordered_map_retains_duplicate_header_keys() {
        let input = r#"[{"request":{"headers":{"X":"first","X":"second"}},"rules":[],"expected":{"http_code":200,"http_code":201}}]"#;
        let cases=convert("fixture.json",input).expect("valid fixture");
        let headers=cases[0]["transactions"][0]["request_headers"].as_array().expect("headers");
        assert_eq!(headers.len(),2);
        assert_eq!(headers[0][1],"first");
        assert_eq!(headers[1][1],"second");
        let expected=cases[0]["ledger"]["assertions"].as_array().expect("ledger");
        assert_eq!(expected.len(),2);
    }
    #[test]
    fn processes_unmodified_official_regression_file() {
        let path="/opt/modsecurity-3.0.17/test/test-cases/regression/action-allow.json";
        let raw=fs::read_to_string(path).expect("official fixture present");
        let cases=convert(path,&raw).expect("official fixture parses");
        assert_eq!(cases.len(),3);
        assert!(cases.iter().all(|c|c["ledger"]["reference"]=="pending"));
        assert_eq!(cases[0]["original"]["source_bytes"],raw);
    }
}

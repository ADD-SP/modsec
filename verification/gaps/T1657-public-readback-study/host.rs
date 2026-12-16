use modsec::{Engine, Header, Outcome, Request, TransactionReadError, ResponseAttachmentError};
use std::borrow::Cow;
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let rules=Engine.load("SecRuleEngine On\n")?;
 let plain=String::from("text/plain; charset=utf-8");
 let first=String::from("text/pear");
 let last=String::from(" text/plum ; fruit=apple");
 let name=String::from("cOnTeNt-TyPe");
 let headers=[Header{name:b"Content-Type",value:first.as_bytes()},Header{name:name.as_bytes(),value:last.as_bytes()},Header{name:b"X-Fruit",value:b"apple"}];
 let mut tx=rules.transaction(Request::new("GET"));
 assert!(tx.readback(b"RESPONSE_CONTENT_TYPE")?.is_none());
 assert!(tx.readback(b"RESPONSE_HEADERS")?.is_none());
 assert!(tx.readback(b"RESPONSE_HEADERS_NAMES")?.is_none());
 println!("unattached: content-type/header-values/header-names=None");
 tx.attach_response_headers(&headers)?;
 let v=tx.readback(b"response_content_type")?.unwrap();
 assert_eq!(v.len(),1);assert!(v[0].key.is_none());assert!(matches!(v[0].bytes,Cow::Borrowed(_)));
 assert_eq!(v[0].bytes.as_ref(),b" text/plum ");assert_eq!(v[0].bytes.as_ptr(),last.as_ptr());
 let vals=tx.readback(b"RESPONSE_HEADERS:content-type")?.unwrap();
 assert_eq!(vals.len(),2);assert_eq!(vals[0].bytes.as_ref(),first.as_bytes());assert_eq!(vals[1].bytes.as_ref(),last.as_bytes());
 assert_eq!(vals[0].key,Some(b"Content-Type".as_slice()));assert_eq!(vals[1].key,Some(name.as_bytes()));
 let names=tx.readback(b"RESPONSE_HEADERS_NAMES:content-type")?.unwrap();assert_eq!(names.len(),2);assert_eq!(names[0].bytes.as_ref(),b"Content-Type");assert_eq!(names[1].bytes.as_ref(),name.as_bytes());
 assert!(tx.readback(b"RESPONSE_HEADERS:missing")?.unwrap().is_empty());
 assert!(tx.readback(b"RESPONSE_HEADERS_NAMES:missing")?.unwrap().is_empty());
 for s in [b"RESPONSE_CONTENT_TYPE:".as_slice(),b"RESPONSE_CONTENT_TYPE:x",b"RESPONSE_CONTENT_TYPES",b"&RESPONSE_CONTENT_TYPE",b" RESPONSE_CONTENT_TYPE",b"RESPONSE_CONTENT_TYPE\xff"] {
  assert!(matches!(tx.readback(s),Err(TransactionReadError::UnsupportedSelector(ref got)) if got==s));
 }
 assert_eq!(tx.attach_response_headers(&headers),Err(ResponseAttachmentError::AlreadyAttached));
 println!("attached: last token borrowed; pointer equals original nonstatic caller slice; header selector multiplicity/spelling/raw bytes retained; missing keys=present empty collection; six invalid forms=typed errors; duplicate attach=typed error");
 // Transfer ownership of a transaction which borrows stack-owned nonstatic strings.
 // Do not transfer only a shared reference (Transaction is not required to be Sync).
 let last_ref=&last; let headers_ref=&headers;
 std::thread::scope(|scope| {
  scope.spawn(move || {
   let v=tx.readback(b"RESPONSE_CONTENT_TYPE").unwrap().unwrap();assert_eq!(v[0].bytes.as_ptr(),last_ref.as_ptr());
   assert_eq!(tx.process_response_headers().unwrap(),Outcome::Continue);
   assert_eq!(tx.attach_response_headers(headers_ref),Err(ResponseAttachmentError::PhaseAlreadyProcessed));
   assert_eq!(tx.readback(b"RESPONSE_CONTENT_TYPE").unwrap().unwrap()[0].bytes.as_ref(),b" text/plum ");
  }).join().unwrap();
 });
 println!("scoped thread: borrowed nonstatic transaction transferred and phase processed; post-phase readback unchanged; late attach=typed error");
 for (label,hs) in [("empty-array",&[][..]),("no-content-type",&[Header{name:b"X-Fruit",value:b"pear"}][..]),("empty-content-type",&[Header{name:b"Content-Type",value:b""}][..])] {
  let tx=rules.transaction(Request::new("GET").with_response_headers(hs));let v=tx.readback(b"RESPONSE_CONTENT_TYPE")?.unwrap();assert_eq!(v.len(),1);assert!(v[0].bytes.is_empty());assert!(v[0].key.is_none());assert!(matches!(v[0].bytes,Cow::Borrowed(_)));println!("{label}: one empty borrowed value, key=None");
 }
 let hs=[Header{name:b"Content-Type",value:plain.as_bytes()}];let tx=rules.transaction(Request::new("GET").with_response_headers(&hs));let v=tx.readback(b"RESPONSE_CONTENT_TYPE")?.unwrap();assert_eq!(v[0].bytes.as_ref(),b"text/plain");assert_eq!(v[0].bytes.as_ptr(),plain.as_ptr());
 println!("ordinary parameter: token text/plain, original pointer retained");
 Ok(())
}

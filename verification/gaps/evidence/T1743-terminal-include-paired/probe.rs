//! Ordinary offline fruit-label consumer; safe public API only.
use modsec::{Engine, Request, RuleLabelLookup, RuleSet, SourceError, Observer, PhaseEvent,
    LogDeliveryObservation, MessageByteMetadata, TxAssignment};
use std::{error::Error, sync::{Arc, Mutex}};
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn opt(b: Option<&[u8]>) -> String { b.map(hex).unwrap_or_else(|| "ABSENT".into()) }
#[derive(Clone, Debug)]
struct Host(Arc<Mutex<(String, usize, String)>>);
impl Observer for Host {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_log_delivery_with_metadata<'a>(&self, e: LogDeliveryObservation<'a>, b: MessageByteMetadata<'a>) {
        let c = self.0.lock().unwrap();
        println!("HOST\t{}\t{}\t{}\t{}\t{}\t{}", c.0,c.1,c.2,e.rule_id,opt(b.message_bytes()),opt(b.logdata_bytes()));
    }
    fn on_tx_assignment(&self, e: TxAssignment<'_>) {
        let c = self.0.lock().unwrap();
        println!("ASSIGN\t{}\t{}\t{}\t{:?}\t{}\t{}", c.0,c.1,c.2,e.rule_id,hex(e.name.as_bytes()),hex(e.value));
    }
}
fn retained(name:&str, n:usize, stage:&str, tx:&modsec::Transaction<'_, '_>) {
    for (i,m) in tx.messages().iter().enumerate() {
        let o = tx.message_contexts().get(i).and_then(|c|c.origin.as_ref());
        println!("RETAINED\t{name}\t{n}\t{stage}\t{i}\t{}\t{}\t{}\t{}\t{}",m.rule_id,
            opt(tx.message_text_bytes(i)),opt(tx.message_logdata_bytes(i)),
            o.map(|o|hex(o.path.to_string_lossy().as_bytes())).unwrap_or_default(),
            o.map(|o|o.line).unwrap_or(0));
    }
    println!("TXREAD\t{name}\t{n}\t{stage}\t{}", opt(tx.tx_get("fruit").unwrap()));
}
fn execute(name:&str, rules:RuleSet) -> Result<(),Box<dyn Error>> {
    for id in [91305,91401,91402,91403,91404,91405,91409] {
        if let RuleLabelLookup::Rule(label) = rules.rule_label(id) {
            println!("META\t{name}\t{id}\t{}\t{}", opt(label.message.map(str::as_bytes)),opt(label.logdata.map(str::as_bytes)));
        }
    }
    let host = Host(Arc::new(Mutex::new((name.to_owned(),0,String::new()))));
    let rules = rules.with_phase_observer(host.clone());
    for (n,method) in ["PUT","GET","PUT"].iter().enumerate() {
        *host.0.lock().unwrap()=(name.to_owned(),n,"connection".into());
        let mut tx=rules.transaction(Request::with_uri(method.as_bytes(),b"/grove")
            .with_protocol(b"HTTP/1.1").with_remote_addr(b"127.0.0.1").with_remote_port(b"12345")
            .with_server_addr(b"127.0.0.1").with_server_port(b"8080"));
        println!("STAGE\t{name}\t{n}\tconnection\t{:?}",tx.process_connection()?);
        println!("INPUT\t{name}\t{n}\t{method}\t/grove\t1.1");
        host.0.lock().unwrap().2="headers".into();
        println!("STAGE\t{name}\t{n}\theaders\t{:?}",tx.process_request_headers()?);
        retained(name,n,"headers",&tx);
        host.0.lock().unwrap().2="body".into();
        println!("STAGE\t{name}\t{n}\tbody\t{:?}",tx.process_request_body()?);
        retained(name,n,"body",&tx);
    }
    Ok(())
}
fn main() -> Result<(),Box<dyn Error>> {
    let args:Vec<String>=std::env::args().collect();
    if args.get(2).map(String::as_str)==Some("--assert-original-no-newline") {
        let p=std::path::Path::new(&args[1]).parent().unwrap().join("minimal-child-eof-root-lf.conf");
        let rules=Engine.load_file(p)?;
        let RuleLabelLookup::Rule(label)=rules.rule_label(91305) else {panic!("missing fruit label")};
        println!("INITIAL_NO_NEWLINE_ACTUAL\t{}", opt(label.message.map(str::as_bytes)));
        assert_eq!(label.message,Some("bilberry-7!\""),"original no-newline positive, deliberately preserved for paired observation");
        println!("INITIAL_NO_NEWLINE_ASSERTION\tPASS");
        return Ok(());
    }
    for line in std::fs::read_to_string(&args[1])?.lines() {
        let a:Vec<&str>=line.split('\t').collect(); let (name,mode,path)=(a[0],a[1],a[2]);
        if mode=="memory" {
            match Engine.load(&std::fs::read_to_string(path)?) {
                Ok(r)=>{println!("LOAD\t{name}\t{mode}\tok");execute(name,r)?;}
                Err(e)=>println!("ERROR\t{name}\t{mode}\tLoad\t{:?}\t{}\t{:?}\t{}",e.kind(),e.line(),e.diagnostic_range(),hex(e.to_string().as_bytes())),
            }
        } else {
            match Engine.load_file_with_receipt(path) {
                Ok((r,reads))=>{
                    println!("LOAD\t{name}\t{mode}\tok");
                    for (i,s) in reads.iter().enumerate() {
                        println!("SOURCE\t{name}\t{i}\t{}\t{}\t{}\t{:?}",hex(s.requested_path.to_string_lossy().as_bytes()),hex(s.resolved_path.to_string_lossy().as_bytes()),hex(&s.bytes),s.ancestry);
                    }
                    execute(name,r)?;
                }
                Err(e)=>{
                    match &e {
                        SourceError::RuleAt{path,source}=>println!("TYPED\t{name}\tRuleAt\t{}\t{:?}\t{}\t{:?}",hex(path.to_string_lossy().as_bytes()),source.kind(),source.line(),source.diagnostic_range()),
                        SourceError::Rule(source)=>println!("TYPED\t{name}\tRule\t{:?}\t{}\t{:?}",source.kind(),source.line(),source.diagnostic_range()),
                        SourceError::Io{..}=>println!("TYPED\t{name}\tIo"),
                        SourceError::IncludeCycle(_)=>println!("TYPED\t{name}\tIncludeCycle"),
                    }
                    println!("ERROR\t{name}\t{mode}\t{}\t{:?}",hex(e.to_string().as_bytes()),e);
                }
            }
        }
    }
    Ok(())
}

use modsec::{ConfigSource, Engine, Header, Request};
use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let paths: Vec<_> = std::env::args().skip(1).collect();
    let contents: Vec<_> = paths.iter().map(fs::read_to_string).collect::<Result<_, _>>()?;
    let units: Vec<_> = paths.iter().zip(&contents).map(|(p,s)| ConfigSource::new(p,s)).collect();
    let mut sets = Vec::new();
    let mut snapshots = Vec::new();
    for g in 0..2 {
        let set = match Engine.load_sources(&units) {
            Ok(set) => set,
            Err(e) => { println!("LOAD\t{g}\tERR\t{e}"); return Ok(()); }
        };
        println!("LOAD\t{g}\tOK");
        assert_eq!(set.enrolled_rules().collect::<Vec<_>>(), set.enrolled_declarations().map(|d|d.enrollment).collect::<Vec<_>>());
        for (i,d) in set.enrolled_declarations().enumerate() {
            println!("DECL\t{g}\t{i}\t{:?}\t{:?}\t{}\t{:?}\t{:?}",d.enrollment.declared_id,d.label.message,d.enrollment.member_count,d.origin,d.label.tags);
        }
        for id in [886501,886502,886503,886504,886505,886506,886508,886509,999999] {
            println!("LEGACY\t{g}\t{id}\t{:?}\t{:?}",set.rule_label(id),set.rule_origin(id));
        }
        snapshots.push(format!("{:?}",set.enrolled_declarations().collect::<Vec<_>>()));
        sets.push(set);
    }
    let headers=[Header{name:b"Host",value:b"fruit.invalid"},Header{name:b"Content-Length",value:b"0"}];
    let response=[Header{name:b"Content-Type",value:b"text/plain"},Header{name:b"Content-Length",value:b"0"}];
    for (g,set) in sets.iter().enumerate() {
        for (t,(method,uri)) in [("PUT","/orchard"),("GET","/orchard"),("PUT","/basket"),("PUT","/orchard")].into_iter().enumerate() {
            println!("INPUT\t{g}\t{t}\t{method}\t{uri}");
            let input=Request::with_uri(method.as_bytes(),uri.as_bytes())
                .with_protocol(b"HTTP/1.1").with_headers(&headers).with_request_body(b"")
                .with_response_headers(&response).with_response_status(200)
                .with_response_protocol(b"HTTP/1.1").with_response_body(b"")
                .with_remote_addr(b"127.0.0.1").with_remote_port(b"14567")
                .with_server_addr(b"127.0.0.1").with_server_port(b"80");
            let mut tx=set.transaction(input);
            println!("PHASE\t{g}\t{t}\t1\t{:?}",tx.process_request_headers());
            println!("PHASE\t{g}\t{t}\t2\t{:?}",tx.process_request_body());
            println!("PHASE\t{g}\t{t}\t3\t{:?}",tx.process_response_headers());
            println!("PHASE\t{g}\t{t}\t4\t{:?}",tx.process_response_body());
            println!("PHASE\t{g}\t{t}\t5\t{:?}",tx.process_logging());
            let contexts=tx.message_contexts();
            assert_eq!(contexts.len(),tx.messages().len());
            for (i,(m,c)) in tx.messages().iter().zip(contexts).enumerate() {
                let origin=c.origin.as_ref().map(|o|format!("{}:{}",o.path.display(),o.line)).unwrap_or_else(||"NONE".into());
                println!("MSG\t{g}\t{t}\t{i}\t{}\t{}\t{}\t{}\t{}",m.rule_id,m.message.as_deref().unwrap_or(""),m.logdata.as_deref().unwrap_or(""),c.phase,origin);
                println!("TAGS\t{g}\t{t}\t{i}\t{}",m.tags.join("\t"));
                println!("CONTEXT\t{g}\t{t}\t{i}\t{}\t{:?}\t{:?}",c.transaction_id,c.decision,c.status);
            }
        }
    }
    for (g,set) in sets.iter().enumerate() {
        assert_eq!(snapshots[g],format!("{:?}",set.enrolled_declarations().collect::<Vec<_>>()));
        println!("STABLE\t{g}\tOK");
    }
    let no_source=Engine.load(&contents.concat())?;
    assert!(no_source.enrolled_declarations().all(|d|d.origin.is_none()));
    println!("MEMORY\tOK");
    Ok(())
}

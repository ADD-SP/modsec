use modsec::{
    Engine, Header, HostStateObservation, Observer, PhaseCallObservation, PhaseEvent, Request,
    RequestBodyBuffer, RequestBodySegments,
};
use std::sync::{Arc, Mutex};
#[derive(Clone, Debug, Default)]
struct Seen(Arc<Mutex<Vec<String>>>);
impl Observer for Seen {
    fn on_phase(&self, _: PhaseEvent) {}
    fn on_host_state(&self, e: HostStateObservation) {
        self.0
            .lock()
            .unwrap()
            .push(format!("HOST {} {:?}", e.ordinal, e.state));
    }
    fn on_phase_call(&self, e: PhaseCallObservation) {
        self.0.lock().unwrap().push(format!(
            "CALL {:?} {} {:?}",
            e.phase, e.invocation, e.result
        ));
    }
}
fn view(t: &modsec::Transaction<'_, '_>, at: &str) {
    let b = t.response_body();
    let r = t.retained_response_body();
    println!(
        "VIEW {at} original={:?} retained={:?} status={:?}",
        b.map(|x| (x.len(), String::from_utf8_lossy(x))),
        r.map(|x| (x.len(), String::from_utf8_lossy(x))),
        t.response_status()
    );
}
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let source = std::fs::read_to_string(&a[1]).unwrap();
    let cases = std::fs::read_to_string(&a[2]).unwrap();
    let observe = a.get(3).is_some_and(|x| x == "observe");
    let seen = Seen::default();
    let mut rules = Engine.load(&source).unwrap();
    println!("LOAD accepted");
    if observe {
        rules = rules.with_phase_observer(seen.clone());
    }
    for line in cases.lines() {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 5);
        println!("CASE {}", c[0]);
        seen.0.lock().unwrap().clear();
        let chunks: Vec<_> = c[4].split('|').map(str::as_bytes).collect();
        let mut seg = RequestBodySegments::new();
        if c[3] != "zero" {
            for p in &chunks {
                seg.append(p).unwrap();
            }
        }
        let mut duplicate = RequestBodySegments::new();
        duplicate.append(b"kiwi").unwrap();
        let mut early_storage = RequestBodyBuffer::new();
        early_storage.append(b"fig").unwrap();
        let mut late_storage = RequestBodyBuffer::new();
        late_storage.append(b"fig").unwrap();
        let mut storage = RequestBodyBuffer::new();
        let mut retry = RequestBodyBuffer::new();
        retry.append(b"fig").unwrap();
        let headers = [Header {
            name: b"Content-Type",
            value: c[1].as_bytes(),
        }];
        let reqheaders = [Header {
            name: b"Host",
            value: b"orchard.invalid",
        }];
        let mut t = rules.transaction(
            Request::with_uri(b"GET", b"/orchard")
                .with_headers(&reqheaders)
                .with_protocol(b"HTTP/1.1")
                .with_remote_addr(b"127.0.0.1")
                .with_remote_port(b"32000")
                .with_server_addr(b"127.0.0.1")
                .with_server_port(b"80"),
        );
        println!(
            "P1 {:?}\nP2 {:?}",
            t.process_request_headers(),
            t.process_request_body()
        );
        t.attach_response_headers(&headers).unwrap();
        if c[3] == "early" {
            let n = seen.0.lock().unwrap().len();
            let e = t.submit_response_body_segments(&seg, &mut early_storage);
            println!("EARLY {e:?}");
            assert!(e.is_err());
            assert_eq!(seen.0.lock().unwrap().len(), n);
        }
        t.attach_response_status(c[2].parse().unwrap()).unwrap();
        t.attach_response_protocol(b"HTTP/1.1").unwrap();
        println!("P3 {:?}", t.process_response_headers());
        if c[3] == "update" {
            println!("UPDATE {:?}", t.update_response_status(202));
            assert_eq!(t.response_status(), Some(202));
        }
        if c[3] != "absent" && c[3] != "early" {
            let r = if c[3] == "whole" {
                t.submit_response_body(c[4].as_bytes())
                    .map_err(|e| format!("{e:?}"))
            } else {
                t.submit_response_body_segments(&seg, &mut storage)
                    .map_err(|e| format!("{e:?}"))
            };
            println!("SUBMIT {r:?}");
            assert!(r.is_ok());
            let b = t.response_body().unwrap();
            assert_eq!(b, chunks.concat());
            if c[3] == "single" || c[3] == "whole" {
                assert_eq!(b.as_ptr(), c[4].as_ptr());
                println!("POINTER direct-borrow=true");
            } else if chunks.len() > 1 {
                assert_ne!(b.as_ptr(), chunks[0].as_ptr());
                println!("POINTER coalesced=true");
            }
        }
        if c[3] == "duplicate" {
            let n = seen.0.lock().unwrap().len();
            let e = t.submit_response_body_segments(&duplicate, &mut retry);
            println!("DUPLICATE {e:?}");
            assert!(e.is_err());
            assert_eq!(seen.0.lock().unwrap().len(), n);
        }
        view(&t, "submitted");
        println!("P4 {:?}", t.process_response_body());
        if c[3] == "late" {
            let n = seen.0.lock().unwrap().len();
            let e = t.submit_response_body_segments(&duplicate, &mut late_storage);
            println!("LATE {e:?}");
            assert!(e.is_err());
            assert_eq!(seen.0.lock().unwrap().len(), n);
        }
        view(&t, "after4");
        println!("P5 {:?}", t.process_logging());
        view(&t, "after5");
        for m in t.messages() {
            println!(
                "MSG {} {} DATA {}",
                m.rule_id,
                m.message.as_deref().unwrap_or(""),
                m.logdata.as_deref().unwrap_or("")
            );
        }
        if observe {
            let events = seen.0.lock().unwrap();
            assert_eq!(
                events
                    .iter()
                    .filter(|e| e.contains("ResponseBodySubmitted"))
                    .count(),
                usize::from(c[3] != "absent" && c[3] != "early")
            );
            assert_eq!(events.iter().filter(|e| e.starts_with("CALL")).count(), 3);
            for e in events.iter() {
                println!("OBS {e}");
            }
        }
        drop(t);
        if c[3] == "early" {
            assert_eq!(early_storage.as_slice(), b"fig");
        }
        if c[3] == "duplicate" {
            assert_eq!(retry.as_slice(), b"fig");
        }
        if c[3] == "late" {
            assert_eq!(late_storage.as_slice(), b"fig");
        }
    }
}

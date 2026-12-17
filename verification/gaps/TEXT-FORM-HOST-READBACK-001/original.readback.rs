use modsec::{Engine, Header, Outcome, Request};
fn main() {
    let rules = Engine.load(include_str!("/tmp/t2557/rules.conf")).unwrap();
    let body = include_bytes!("/tmp/t2557/body.txt");
    let headers = [Header { name: b"Content-Type", value: b"multipart/form-data; boundary=herbs" }];
    for n in 0..3 {
        let request = Request::new("POST").with_headers(&headers);
        let request = if n == 1 { request } else { request.with_request_body(body) };
        let mut tx = rules.transaction(request);
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_headers().unwrap(), Outcome::Continue);
        assert!(tx.request_body_arguments().is_none());
        assert_eq!(tx.process_request_body().unwrap(), Outcome::Continue);
        for phase in [2, 3, 5] {
            if phase == 3 { assert_eq!(tx.process_response_headers().unwrap(), Outcome::Continue); }
            if phase == 5 { assert_eq!(tx.process_logging().unwrap(), Outcome::Continue); }
            if n == 1 {
                assert!(tx.request_body_arguments().is_none());
            } else {
                assert_eq!(tx.request_body_processor(), "MULTIPART");
                let args = tx.request_body_arguments().unwrap();
                let pairs: Vec<_> = args.iter().map(|a| (a.name.as_bytes(), a.value.as_bytes())).collect();
                assert_eq!(pairs, vec![(b"mint".as_slice(), b"green".as_slice()), (b"sage", b""), (b"mint", b"fresh")]);
                assert_eq!(args.iter().filter(|a| a.name.as_bytes() == b"mint").count(), 2);
                assert_eq!(args.iter().filter(|a| a.name.as_bytes() == b"thyme").count(), 0);
                assert!(tx.request_body_argument_part_headers(3).is_none());
                assert!(tx.request_body_argument_part_headers(1).unwrap().windows(4).any(|w| w == b"sage"));
            }
        }
        for m in tx.messages() { println!("{} {}", n, m.message.as_deref().unwrap_or("")); }
    }
    eprintln!("host readback: phases 2/3/5, ordered byte names/values, repeated and absent selection, empty value, part headers, pre-body absence and three-transaction isolation passed");
}

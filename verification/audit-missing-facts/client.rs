use modsec::{Engine, Header, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    let config = std::fs::read_to_string(&a[1])?;
    let rules = Engine.load(&config)?.with_configured_audit(&a[2])?;
    println!(
        "LOAD accepted diagnostics={:?}",
        rules.configured_audit_diagnostics()
    );
    let missing = &a[3];
    for (n, (uri, status)) in [
        ("/allow-log", 200),
        ("/plain", 200),
        ("/stop-log", 429),
        ("/status-log", 429),
        ("/plain", 429),
        ("/status-log", 200),
    ]
    .iter()
    .enumerate()
    {
        let id = format!("willow-{n}");
        let req = [
            Header {
                name: b"Host",
                value: b"willow.invalid",
            },
            Header {
                name: b"X-Cedar",
                value: b"north",
            },
            Header {
                name: b"X-Cedar",
                value: b"south",
            },
            Header {
                name: b"x-willow",
                value: id.as_bytes(),
            },
        ];
        let resp = [
            Header {
                name: b"Content-Type",
                value: b"text/plain",
            },
            Header {
                name: b"X-Cedar",
                value: b"east",
            },
            Header {
                name: b"X-Cedar",
                value: id.as_bytes(),
            },
            Header {
                name: b"x-willow",
                value: b"west",
            },
        ];
        let mut request = Request::with_uri(b"POST", uri.as_bytes())
            .with_unique_id(id.as_bytes())
            .with_headers(&req)
            .with_protocol(b"HTTP/1.1");
        if missing != "connection" {
            request = request
                .with_remote_addr(b"192.0.2.51")
                .with_remote_port(b"8513")
                .with_server_addr(b"192.0.2.52")
                .with_server_port(b"8081");
        }
        let mut tx = rules.transaction(request);
        println!(
            "TX {id} uri={uri} status={status} request_headers={:?}",
            tx.process_request_headers()
        );
        println!(
            "TX {id} attach_request={:?}",
            tx.attach_request_body(b"willow\nleaf")
        );
        println!("TX {id} request_body={:?}", tx.process_request_body());
        println!(
            "TX {id} attach_status={:?} attach_protocol={:?}",
            tx.attach_response_status(*status),
            tx.attach_response_protocol(b"HTTP/1.1")
        );
        if missing != "response" {
            println!(
                "TX {id} attach_response={:?}",
                tx.attach_response_headers(&resp)
            );
        }
        println!(
            "TX {id} response_headers={:?}",
            tx.process_response_headers()
        );
        println!(
            "TX {id} attach_body={:?}",
            tx.attach_response_body(b"branch\ncone")
        );
        println!("TX {id} response_body={:?}", tx.process_response_body());
        println!("TX {id} logging={:?}", tx.process_logging());
        println!("TX {id} messages={:?}", tx.retained_messages());
    }
    Ok(())
}

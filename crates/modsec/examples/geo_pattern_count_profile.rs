//! Offline public API configured lookup replay against supplied fixture records.
use modsec::{Engine, Header, Outcome, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("expected local database path")?;
    let target = std::env::args().nth(2).ok_or("expected GEO selector")?;
    let operand = std::env::args().nth(3).ok_or("expected operand")?;
    let operator = std::env::args()
        .nth(4)
        .unwrap_or_else(|| "@streq".to_owned());
    let mut source = format!(
        "SecRuleEngine On\nSecGeoLookupDb {path}\nSecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:279301,phase:1,pass,setvar:tx.hit=1\"\nSecRule {target} \"{operator} {operand}\" \"id:279302,phase:2,deny,status:409,setvar:tx.times=+1,msg:'%{{MATCHED_VAR_NAME}}=%{{MATCHED_VAR}}',setvar:tx.name=%{{MATCHED_VAR_NAME}},setvar:tx.value=%{{MATCHED_VAR}}\"\n"
    );
    source.push_str("SecRule REQUEST_METHOD \"@geoLookup\" \"id:279303,phase:1,pass\"\n");
    print!("INPUT\n{source}");
    let rules = match Engine.load(&source) {
        Ok(rules) => {
            println!("LOAD 1");
            rules
        }
        Err(error) => {
            println!("LOAD 0");
            eprintln!("{error}");
            return Ok(());
        }
    };
    for value in [
        "200.249.12.31",
        "81.2.69.160",
        "192.0.2.1",
        "::1",
        "",
        "127.0.0.1",
    ] {
        let headers = [Header {
            name: b"X-Address",
            value: value.as_bytes(),
        }];
        let mut tx =
            rules.transaction(Request::with_uri(b"GET", b"/fixture").with_headers(&headers));
        tx.process_request_headers()?;
        let outcome = tx.process_request_body()?;
        println!("HEADERS 1");
        let (deny, status) = match outcome {
            Outcome::Continue => (0, 200),
            Outcome::Deny { status, .. } => (1, status),
            other => return Err(format!("unexpected {other:?}").into()),
        };
        println!("VALUE [{value}] BODY_RETURN 1 DENY {deny} STATUS {status}");
        for message in tx.messages() {
            if let Some(message) = &message.message {
                println!("MESSAGE [{message}]");
            }
        }
        for key in ["name", "value", "times"] {
            println!(
                "TX:{key}=[{}]",
                String::from_utf8_lossy(tx.tx_get(key)?.unwrap_or_default())
            );
        }
        for name in [
            "COUNTRY_CODE",
            "COUNTRY_NAME",
            "COUNTRY_CONTINENT",
            "CITY",
            "POSTAL_CODE",
            "LATITUDE",
            "LONGITUDE",
        ] {
            println!(
                "{name}=[{}]",
                String::from_utf8_lossy(tx.geo_value(name).unwrap_or_default())
            );
        }
    }
    Ok(())
}

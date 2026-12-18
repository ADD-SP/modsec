//! Offline public API configured lookup replay against supplied fixture records.
use modsec::{Engine, Header, Outcome, Request};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("expected local database path")?;
    let target = std::env::args().nth(2).ok_or("expected GEO selector")?;
    let source = format!(
        "SecRuleEngine On\nSecGeoLookupDb {path}\nSecRule REQUEST_HEADERS:X-Address \"@geoLookup\" \"id:279301,phase:1,pass,setvar:tx.hit=1\"\nSecRule {target} \"@streq Recife\" \"id:279302,phase:1,deny,status:409,setvar:tx.name=%{{MATCHED_VAR_NAME}},setvar:tx.value=%{{MATCHED_VAR}}\"\n"
    );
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
        let outcome = tx.process_request_headers()?;
        let (deny, status) = match outcome {
            Outcome::Continue => (0, 200),
            Outcome::Deny { status, .. } => (1, status),
            other => return Err(format!("unexpected {other:?}").into()),
        };
        println!("VALUE [{value}] PHASE 1 DENY {deny} STATUS {status}");
        for key in ["name", "value"] {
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

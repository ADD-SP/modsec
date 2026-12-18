// Offline diagnostic for strict Base64 byte semantics; see BASE64-NUL-PREFIX-001.
use modsec::{Engine, Header, Request, Transformation, apply_transformations};
use std::io::{self, BufRead};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq 4150504c45\" \"id:27901,phase:1,deny,status:409,t:none,t:base64Decode,t:uppercase,t:hexEncode,chain\"\n",
        "SecRule REQUEST_METHOD \"@streq GET\" \"t:none\"\n",
    )).unwrap();
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut fields = line.split_whitespace();
        let id = fields.next().unwrap();
        let encoded = fields.next().unwrap();
        let input: Vec<u8> = if encoded == "-" {
            vec![]
        } else {
            (0..encoded.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&encoded[i..i + 2], 16).unwrap())
                .collect()
        };
        let output = apply_transformations(&input, &[Transformation::Base64Decode]);
        print!(
            "{id}\t{}\t{}\t{}\t{}",
            input.len(),
            hex(&input),
            output.len(),
            hex(&output)
        );
        for method in [b"GET".as_slice(), b"POST"] {
            let headers = [Header {
                name: b"X-Fruit",
                value: &input,
            }];
            let mut tx =
                rules.transaction(Request::with_uri(method, b"/fruit").with_headers(&headers));
            print!(
                "\t{}:{:?}",
                std::str::from_utf8(method).unwrap(),
                tx.process_request_headers().unwrap()
            );
        }
        println!();
    }
    eprintln!(
        "unknown transformation accepted={}",
        Engine
            .load(
                "SecRule REQUEST_METHOD \"@streq apple\" \"id:27903,phase:1,t:base64DecodeMissing\""
            )
            .is_ok()
    );
}

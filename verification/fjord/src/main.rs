use std::env;
use std::io::{self, Write};

#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn pick<'a>(&mut self, xs: &'a [&'a str]) -> &'a str {
        xs[(self.next() as usize) % xs.len()]
    }
}

fn case(seed: u64, mode: &str, index: u64) -> String {
    let mut r = Rng(seed.wrapping_add(index));
    let id = format!("fjord-{seed:016x}-{index:016x}");
    let tx = format!(
        "\"transactions\":[{{\"method\":\"{}\",\"uri\":\"/fjord/{index}\",\"request_headers\":[[\"{}\",\"{}\"]],\"request_body\":[\"{}\"]}}]",
        r.pick(&["GET", "POST", "PUT"]),
        r.pick(&["X-Fjord", "Content-Type", "X-Trace"]),
        r.pick(&["alpha", "beta", "1"]),
        r.pick(&["", "sample", "a=1&b=two"])
    );
    let rule = match mode {
        "foundation" => match index % 5 {
            0 => "SecRule REQUEST_METHOD \"@streq GET\" \"id:910001,phase:1,pass,log\"",
            1 => "SecRule REQUEST_URI \"@contains fjord\" \"id:910002,phase:1,pass,setvar:tx.fjord=1\"",
            2 => "SecRule TX:fjord \"@streq 1\" \"id:910003,phase:1,deny,status:403\"",
            3 => "SecAction \"id:910004,phase:1,pass,setvar:tx.count=+1\"",
            _ => "SecRule REQUEST_HEADERS:X-Fjord \"@rx ^(alpha|beta)$\" \"id:910005,phase:1,pass,t:lowercase\"",
        }.to_string(),
        "mutation" if index.is_multiple_of(4) => "SecRule REQUEST_METHOD \"@streq GET\" \"id:bad,phase:bogus\"".to_string(),
        "mutation" if index % 4 == 1 => "SecRule REQUEST_URI \"@contains x\" \"id:910006,phase:1,unknown_action\"".to_string(),
        _ => {
            let var = r.pick(&["REQUEST_METHOD", "REQUEST_URI", "REQUEST_HEADERS:X-Fjord", "ARGS", "REQUEST_BODY"]);
            let op = r.pick(&["@streq GET", "@contains fjord", "@rx ^[a-z]+$", "@pm alpha beta", "@eq 7"]);
            let action = r.pick(&["pass,log", "pass,setvar:tx.fjord=1", "deny,status:403", "pass,t:lowercase", "pass,chain"]);
            let idn = 920000 + (r.next() % 70000);
            format!("SecRule {var} \"{op}\" \"id:{idn},phase:{},{}\"", 1 + r.next() % 5, action)
        }
    };
    let rules = format!("SecRuleEngine On\nSecRequestBodyAccess On\n{rule}\n");
    format!(
        "{{\"v\":1,\"id\":\"{id}\",\"rules\":{},{} }}",
        json(&rules),
        tx
    )
}

fn json(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c < ' ' => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn run() -> Result<(), String> {
    let mut seed = None;
    let mut count = None;
    let mut offset = 0;
    let mut mode = None;
    let mut args = env::args().skip(1);
    while let Some(a) = args.next() {
        let v = args
            .next()
            .ok_or_else(|| format!("missing value for {a}"))?;
        match a.as_str() {
            "--seed" => seed = Some(v.parse::<u64>().map_err(|e| e.to_string())?),
            "--count" => count = Some(v.parse::<u64>().map_err(|e| e.to_string())?),
            "--offset" => offset = v.parse::<u64>().map_err(|e| e.to_string())?,
            "--mode"
                if ["grammar", "combination", "mutation", "mixed", "foundation"]
                    .contains(&v.as_str()) =>
            {
                mode = Some(v)
            }
            _ => return Err(format!("unknown argument/value: {a} {v}")),
        }
    }
    let seed = seed.ok_or("--seed required")?;
    let count = count.ok_or("--count required")?;
    let mode = mode.ok_or("--mode required")?;
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for i in offset..offset.checked_add(count).ok_or("range overflow")? {
        let selected = if mode == "mixed" {
            ["grammar", "combination", "mutation"][(i % 3) as usize]
        } else {
            &mode
        };
        writeln!(out, "{}", case(seed, selected, i)).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("fjord: {e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_and_shardable() {
        assert_eq!(case(9, "grammar", 3), case(9, "grammar", 3));
        assert_eq!(case(9, "grammar", 3), case(9, "grammar", 3));
    }
    #[test]
    fn emits_transport_shape() {
        let c = case(1, "foundation", 0);
        assert!(c.starts_with("{\"v\":1,"));
        assert!(c.contains("\"transactions\":[{"));
        assert!(c.contains("SecRuleEngine On"));
    }
    #[test]
    fn json_escapes() {
        assert_eq!(json("a\n\"b"), "\"a\\n\\\"b\"");
    }
}

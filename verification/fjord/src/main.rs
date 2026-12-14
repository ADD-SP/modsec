use std::env;
use std::io::{self, Write};
mod grammar;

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
        xs[(self.next() % xs.len() as u64) as usize]
    }
}
fn cycle<'a>(items: &'a [&'a str], index: u64) -> &'a str {
    items[(index % items.len() as u64) as usize]
}
// These rows are executable target/operator pairs rather than an unconstrained
// Cartesian product (which would generate many meaningless combinations).
const COMBINATION_PAIRS: &[(&str, &str)] = &[
    ("REQUEST_METHOD", "@streq GET"),
    ("REQUEST_METHOD", "@within GET POST"),
    ("REQUEST_METHOD", "@rx ^(GET|POST)$"),
    ("REQUEST_METHOD", "!@streq TRACE"),
    ("REQUEST_URI", "@beginsWith /fjord"),
    ("REQUEST_URI", "@contains fjord"),
    ("REQUEST_URI", "@endsWith alpha"),
    ("REQUEST_URI", "@rx ^/fjord/"),
    ("REQUEST_HEADERS:X-Fjord", "@contains alpha"),
    ("REQUEST_HEADERS:X-Fjord", "@rx ^(alpha|beta)$"),
    ("REQUEST_HEADERS:X-Fjord", "@streq alpha"),
    ("ARGS", "@contains alpha"),
    ("ARGS", "@rx ^alpha"),
    ("ARGS", "@pm alpha beta"),
    ("REQUEST_BODY", "@contains alpha"),
    ("REQUEST_BODY", "@rx alpha"),
    ("RESPONSE_STATUS", "@eq 418"),
    ("RESPONSE_STATUS", "@gt 400"),
    ("RESPONSE_HEADERS:X-Fjord", "@contains alpha"),
    ("RESPONSE_HEADERS:X-Fjord", "@streq alpha"),
    ("RESPONSE_BODY", "@contains alpha"),
    ("RESPONSE_BODY", "@rx ^alpha"),
    ("TX:fjord", "@eq 7"),
    ("TX:fjord", "@streq 7"),
];
#[derive(Clone, Copy)]
enum MatchSample {
    Hit,
    Miss,
}

/// Choose an actual transaction value compatible with the generated target and
/// operator. The alternating miss is intentional: both truth outcomes are
/// exercised without relying on irrelevant random request fields.
fn target_sample(target: &str, op: &str, sample: MatchSample) -> (&'static str, &'static str) {
    let hit = matches!(sample, MatchSample::Hit);
    if target == "REQUEST_METHOD" {
        // `@within GET POST` accepts both ordinary methods, while the regex
        // accepts both as well. Use a disjoint token for all miss fixtures.
        // The streq and negated-streq rows have their own polarity.
        return match op {
            "@within GET POST" | "@rx ^(GET|POST)$" => (if hit { "GET" } else { "TRACE" }, ""),
            "!@streq TRACE" => (if hit { "GET" } else { "TRACE" }, ""),
            _ => (if hit { "GET" } else { "POST" }, ""),
        };
    }
    if target == "REQUEST_URI" || target == "REQUEST_FILENAME" || target == "PATH_INFO" {
        return (if hit { "/fjord/alpha" } else { "/plain" }, "");
    }
    if target.starts_with("REQUEST_HEADERS:") {
        return (if hit { "alpha" } else { "omega" }, "header");
    }
    if target == "REQUEST_BODY" || target == "ARGS" || target == "ARGS_POST" {
        if op == "@pm alpha beta" {
            return (if hit { "alpha beta" } else { "omega" }, "body");
        }
        if target == "ARGS" || target == "ARGS_POST" {
            return (if hit { "x=alpha" } else { "x=omega" }, "body");
        }
        return (if hit { "alpha=7" } else { "omega=2" }, "body");
    }
    if target.starts_with("RESPONSE_HEADERS:") || target == "RESPONSE_BODY" {
        return (if hit { "alpha" } else { "omega" }, "response");
    }
    if target.starts_with("RESPONSE_") {
        return (if hit { "418" } else { "200" }, "response");
    }
    if target.starts_with("TX:") {
        return (if hit { "7" } else { "2" }, "tx");
    }
    // Data-independent variables/operators still get a useful ordinary fixture.
    let _ = op;
    (if hit { "GET" } else { "POST" }, "")
}
// Expand selected official SecLang productions using mixed-radix traversal.
// variables_may_be_quoted -> var / exclusion / count / PIPE var; op ->
// op_before_init / negated op / runtime regex; actions_may_quoted -> act / list.
// A bounded recursive SecLang tree. Depth and sibling count are chosen from
// the case index, so every seed traverses actual structural (not ID-only) growth.
#[derive(Clone)]
enum RuleNode {
    Leaf(String),
    Chain(String, Box<RuleNode>),
    Sequence(Box<RuleNode>, Box<RuleNode>),
}
impl RuleNode {
    fn render(&self) -> String {
        match self {
            Self::Leaf(s) => s.clone(),
            Self::Chain(head, child) => {
                let chained = head.rfind('"').map_or_else(
                    || format!("{head},chain"),
                    |end| format!("{},chain{}", &head[..end], &head[end..]),
                );
                format!("{chained}\n {}", child.render())
            }
            Self::Sequence(a, b) => format!("{}\n{}", a.render(), b.render()),
        }
    }
}
fn recursive_parent(index: u64, id: u64) -> String {
    let levels = 1 + (index % 4) as usize;
    let mut node = RuleNode::Leaf(
        // Chain members in ModSecurity 3.0.17 are deliberately non-disruptive
        // and do not carry rule-level actions. The chain starter owns effects.
        format!(
            "SecRule REQUEST_URI \"@contains fjord\" \"id:{},phase:1,t:none\"",
            id + 10
        ),
    );
    for level in 0..levels {
        node = if (index >> level) & 1 == 0 && matches!(node, RuleNode::Leaf(_)) {
            RuleNode::Chain(
                format!(
                    "SecRule REQUEST_METHOD \"@streq GET\" \"id:{},phase:1,pass,log\"",
                    id + level as u64
                ),
                Box::new(node),
            )
        } else {
            RuleNode::Sequence(
                Box::new(RuleNode::Leaf(format!(
                    "SecRule REQUEST_METHOD \"@streq GET\" \"id:{},phase:1,pass,log\"",
                    id + level as u64
                ))),
                Box::new(node),
            )
        };
    }
    node.render()
}

/// Compose a source-traced official SecRule chain whose head owns rule-level
/// metadata/actions and whose child uses only chain-legal transformations.
fn official_chain(index: u64, id: u64) -> Option<grammar::DerivationNode> {
    let find = |prod: &str, token: &str| {
        (0..grammar::source_alternative_count()).find(|&n| {
            grammar::source_alternative(n).is_some_and(|(p, rhs)| p == prod && rhs.contains(token))
                && grammar::classify_alternative(n)
                    == Some(grammar::AlternativeClass::ConcreteWitness)
        })
    };
    let head_alt = find("expression", "DIRECTIVE")?;
    let action_alt = find("act", "ACTION_PASS")?;
    let child_alt = find("variables_may_be_quoted", "var")?;
    let child_var_alt = (0..grammar::source_alternative_count()).find(|&n| {
        grammar::source_alternative(n).is_some_and(|(p, _)| p == "var")
            && grammar::classify_alternative(n) == Some(grammar::AlternativeClass::ConcreteWitness)
    })?;
    let negative = !index.is_multiple_of(2);
    let op = if negative {
        "@streq POST"
    } else {
        "@streq GET"
    };
    let head = format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,chain,pass,log\"");
    let child = format!("SecRule REQUEST_URI \"{op}\" \"t:none\"");
    Some(grammar::DerivationNode {
        production: "expression",
        alternative: head_alt,
        emitted: format!("{head}\n {child}"),
        children: vec![
            grammar::DerivationNode {
                production: "act",
                alternative: action_alt,
                emitted: "pass,log".into(),
                children: vec![],
            },
            grammar::DerivationNode {
                production: "variables_may_be_quoted",
                alternative: child_alt,
                emitted: child,
                children: vec![grammar::DerivationNode {
                    production: "var",
                    alternative: child_var_alt,
                    emitted: "REQUEST_URI".into(),
                    children: vec![],
                }],
            },
        ],
    })
}
fn mutate_parent(parent: &str, category: u64) -> String {
    match category % 16 {
        0 => parent.replace("@streq GET", "@streq POST"),
        1 => parent.replace("phase:1", "phase:9"),
        2 => parent.replace("pass,log", "pass,not_an_action"),
        3 => parent.replace("id:", "id:bad"),
        4 => parent.replace("REQUEST_METHOD", "UNKNOWN_VARIABLE"),
        5 => parent.replace("@streq", "@notARealOperator"),
        6 => parent.replace('"', ""),
        7 => parent.replace(',', ""),
        8 => parent.replace("SecRule", "SecRule SecRule"),
        9 => parent.replace('\n', " "),
        10 => parent.replace("\"", "\"unterminated"),
        11 => parent.replace("SecRule", "SecAction"),
        12 => parent.replace("phase:1", "phase:"),
        13 => parent.replace("@contains fjord", "@containsWord fjord"),
        14 => parent.replace("pass,log", "pass,not_an_action"),
        _ => parent.replace("\n", "\\\n"),
    }
}
/// Stable names for the systematic mutation axis. The control is emitted at
/// index 0 of each 17-case block; indices 1..=16 select these categories.
const MUTATION_CATEGORIES: [&str; 16] = [
    "target_value",
    "invalid_phase",
    "unknown_action",
    "malformed_id",
    "unknown_variable",
    "unknown_operator",
    "quote_removal",
    "separator_removal",
    "directive_arity",
    "line_boundary",
    "unterminated_quote",
    "directive_swap",
    "empty_phase",
    "operator_spelling",
    "unknown_action_duplicate",
    "continuation",
];
fn quoted(s: &str) -> String {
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
struct Generated {
    rules: String,
    tx: String,
    id: String,
    derivation: Option<grammar::DerivationNode>,
}
fn generation(seed: u64, mode: &str, i: u64) -> Generated {
    let mut r = Rng(seed ^ i.wrapping_mul(0xd6e8feb86659fd93));
    // Seed-rotate the complete combination cycle so seeds change semantic
    // operands and paired values, not merely IDs. Global indices remain stable
    // under offset sharding.
    let combination_index = i.wrapping_add(seed % (COMBINATION_PAIRS.len() as u64 * 18 * 8));
    let vars = [
        "REQUEST_METHOD",
        "REQUEST_URI",
        "REQUEST_HEADERS:X-Fjord",
        "ARGS",
        "ARGS_NAMES",
        "REQUEST_BODY",
        "REQUEST_LINE",
        "REQUEST_PROTOCOL",
        "REQUEST_FILENAME",
        "QUERY_STRING",
        "REQUEST_URI_RAW",
        "REQUEST_HEADERS_NAMES",
        "REQUEST_COOKIES",
        "REQUEST_COOKIES_NAMES",
        "ARGS_GET",
        "ARGS_POST",
        "ARGS_COMBINED_SIZE",
        "REQUEST_BODY_LENGTH",
        "REQUEST_BASENAME",
        "PATH_INFO",
        "REMOTE_ADDR",
        "REMOTE_PORT",
        "SERVER_ADDR",
        "SERVER_PORT",
        "SERVER_NAME",
        "RESPONSE_STATUS",
        "RESPONSE_PROTOCOL",
        "RESPONSE_HEADERS",
        "RESPONSE_HEADERS_NAMES",
        "RESPONSE_BODY",
        "RESPONSE_CONTENT_TYPE",
        "RESPONSE_CONTENT_LENGTH",
        "TX:0",
        "TX:1",
        "TX:MSC_PARSE_ERROR",
        "TIME_YEAR",
        "TIME_WDAY",
        "UNIQUE_ID",
        "FILES",
        "FILES_NAMES",
        "GEO:COUNTRY_CODE",
    ];
    let ops = [
        "@streq GET",
        "@contains fjord",
        "@rx ^[a-z]+$",
        "@pm alpha beta",
        "@eq 7",
        "@beginsWith /",
        "@within GET POST",
        "@validateByteRange 0-255",
        "@endsWith .txt",
        "@gt 10",
        "@ge 10",
        "@lt 100",
        "@le 100",
        "@streq /",
        "@containsWord admin",
        "@detectSQLi",
        "@detectXSS",
        "@rx (?i)fjord",
        "@pm alpha beta",
    ];
    let txvars = ["tx.fjord", "tx.count", "tx.flag", "tx.score"];
    let transforms = [
        "t:none",
        "t:lowercase",
        "t:trim",
        "t:urlDecodeUni",
        "t:normalizePath",
        "t:compressWhitespace",
        "t:upperCase",
        "t:urlDecode",
        "t:htmlEntityDecode",
        "t:removeNulls",
        "t:removeWhitespace",
        "t:base64Decode",
        "t:hexDecode",
        "t:md5",
        "t:length",
        "t:jsDecode",
        "t:cssDecode",
        "t:escapeSeqDecode",
    ];
    let actions = [
        "pass,log,msg:'fjord synthetic'",
        "pass,setvar:tx.fjord=1",
        "pass,setvar:tx.count=+1",
        "deny,status:403,log",
        "pass,expirevar:tx.fjord=10",
        "pass,ctl:ruleEngine=On",
        "pass,capture",
        "pass,logdata:%{MATCHED_VAR}",
    ];
    let id = 930000 + (r.next() % 60000);
    let phase = 1 + r.next() % 5;
    let mut derivation = None;
    let rule = match mode {
        "foundation" => match i % 9 {
            0 => format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""),
            1 => format!(
                "SecRule REQUEST_URI \"@contains fjord\" \"id:{id},phase:1,pass,setvar:tx.fjord=1\"\nSecRule TX:fjord \"@streq 1\" \"id:{},phase:1,deny,status:403\"",
                id + 1
            ),
            2 => format!("SecRule TX:fjord \"@streq 1\" \"id:{id},phase:1,deny,status:403\""),
            3 => format!("SecAction \"id:{id},phase:1,pass,setvar:tx.count=+1\""),
            4 => format!(
                "SecRule REQUEST_HEADERS:X-Fjord \"@rx ^(alpha|beta)$\" \"id:{id},phase:1,pass,t:lowercase\""
            ),
            5 => format!(
                "SecRule REQUEST_METHOD \"@streq POST\" \"id:{id},phase:2,pass,chain\"\n SecRule ARGS \"@contains alpha\" \"t:none\""
            ),
            6 => format!(
                "SecRule REQUEST_URI \"@contains block\" \"id:{id},phase:1,deny,status:418\""
            ),
            7 => format!(
                "SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{},phase:1,pass,setvar:tx.seen=1\"",
                id + 1
            ),
            // A deliberately invalid phase is the rejection-side foundation
            // witness. Keep an ordinary paired transaction so the transport
            // remains uniform even though a conforming loader rejects it.
            _ => format!("SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:9,pass,log\""),
        },
        "mutation" => {
            // Mutate real parents from several recursive grammar families.
            // Each mutation changes a token, delimiter, arity, or line boundary;
            // it is not identifier-only entropy. Keep the paired transaction
            // regardless of whether the changed rule is accepted.
            let mut parent_rng = Rng(seed ^ (i / 17).wrapping_mul(0xd6e8feb86659fd93));
            let parent_index = (i / 17).wrapping_add(parent_rng.next() % 4096);
            // Start from the recursive SecRule tree renderer for every mutation
            // family. Its depth, chain/sequence shape, and rule operands vary
            // with the independently seeded parent index; this avoids labeling
            // arbitrary possibly malformed templates as mutation parents.
            let parent = recursive_parent(parent_index, id);
            if i.is_multiple_of(17) {
                parent
            } else {
                mutate_parent(&parent, (i - 1) % MUTATION_CATEGORIES.len() as u64)
            }
        }
        "grammar" if i % 32 == 2 => {
            format!("SecRule ARGS|!ARGS:password \"@streq GET\" \"id:{id},phase:1,pass,log\"")
        }
        "grammar" if i % 5 == 3 => {
            let node = official_chain(i, id).expect("pinned SecRule chain alternatives exist");
            let emitted = node.emitted.clone();
            derivation = Some(node);
            emitted
        }
        "grammar" => match i % 5 {
            0 => recursive_parent(i.wrapping_add(r.next()), id),
            1 => grammar::derive_rule(i.wrapping_add(r.next()), id),
            2 => grammar::derive(i.wrapping_add(r.next()), id).render(),
            3 => match grammar::derive_composed(i.wrapping_add(r.next()), id, (i % 4) as usize) {
                Some(node) => {
                    let emitted = node.emitted.clone();
                    derivation = Some(node);
                    emitted
                }
                None => grammar::derive_rule(i, id),
            },
            _ => {
                // Rotate through the exact extracted source inventory instead
                // of randomly sampling it, so long runs and shards have
                // predictable alternative-level reachability.
                let alternative = grammar::witnessed_source_ordinal(i / 5, seed)
                    .expect("the pinned grammar inventory has witnessed alternatives");
                grammar::derive_source_alternative(alternative, id)
                    .expect("the witnessed selector returns renderable alternatives")
            }
        },
        _ => {
            // Combination mode walks a Cartesian cycle instead of randomly
            // resampling the same few lucky dimensions for a fixed seed.
            let (var, op) = if mode == "combination" {
                // Keep the rule operands coupled to the witness row used to
                // construct its transaction below. Otherwise the advertised
                // hit/miss fixture could exercise unrelated variables.
                COMBINATION_PAIRS[(combination_index as usize) % COMBINATION_PAIRS.len()]
            } else {
                (r.pick(&vars), r.pick(&ops))
            };
            let trans = if mode == "combination" {
                // Mixed-radix enumeration makes each pair cross every
                // transformation before advancing the action dimension.
                cycle(
                    &transforms,
                    combination_index / COMBINATION_PAIRS.len() as u64,
                )
            } else {
                r.pick(&transforms)
            };
            let act = if mode == "combination" {
                cycle(
                    &actions,
                    combination_index / (COMBINATION_PAIRS.len() * transforms.len()) as u64,
                )
            } else {
                r.pick(&actions)
            };
            if mode == "combination" {
                // Enumerate the full variable/operator/transformation/action
                // product. The old implementation selected an unrelated short
                // action pool and consequently never exercised `act` here.
                let action = cycle(
                    &actions,
                    combination_index / (COMBINATION_PAIRS.len() * transforms.len()) as u64,
                );
                // Respect v3 transaction phase availability for response and
                // late-request variables instead of pairing them arbitrarily
                // with phase 1. This makes the Cartesian samples executable
                // probes rather than syntax-only combinations.
                let compatible_phase = if matches!(var, "RESPONSE_STATUS" | "RESPONSE_PROTOCOL") {
                    3
                } else if var.starts_with("RESPONSE_") {
                    4
                } else if matches!(var, "REQUEST_BODY" | "ARGS_POST" | "FILES" | "FILES_NAMES")
                    || var.starts_with("TX:")
                {
                    2
                } else {
                    1
                };
                format!(
                    "SecRule {var} \"{op}\" \"id:{id},phase:{compatible_phase},{trans},{action}\""
                )
            } else {
                match i % 6 {
                    0 => format!(
                        "SecAction \"id:{id},phase:{phase},pass,setvar:{}=+1\"",
                        r.pick(&txvars)
                    ),
                    1 => format!(
                        "SecRule {var} \"{op}\" \"id:{id},phase:{phase},chain,pass\"\n SecRule {} \"@contains {}\" \"t:none,setvar:{}=1\"",
                        r.pick(&vars),
                        r.pick(&["alpha", "fjord", "GET"]),
                        r.pick(&txvars)
                    ),
                    2 => format!(
                        "SecRule {var} \"{op}\" \"id:{id},phase:{phase},capture,{trans},{act}\""
                    ),
                    3 => format!(
                        "SecRule {var} \"{op}\" \"id:{id},phase:{phase},pass\"\nSecRule {} \"@streq {}\" \"id:{},phase:{phase},deny,status:403\"",
                        r.pick(&vars),
                        r.pick(&["GET", "POST", "/fjord"]),
                        id + 1
                    ),
                    4 => format!(
                        "SecRule {var}|{} \"{op}\" \"id:{id},phase:{phase},t:none,{trans},{act}\"",
                        r.pick(&vars)
                    ),
                    _ => format!(
                        "SecRule {var} \"{op}\" \"id:{id},phase:{phase},chain,pass\"\n SecRule {} \"@rx ^.*$\" \"t:lowercase, setvar:{}=+1\"",
                        r.pick(&vars),
                        r.pick(&txvars)
                    ),
                }
            }
        }
    };
    let combo_pair = if mode == "combination" {
        Some(COMBINATION_PAIRS[(combination_index as usize) % COMBINATION_PAIRS.len()])
    } else {
        None
    };
    let combo_target = combo_pair.map(|pair| pair.0);
    let combo_operator = combo_pair.map(|pair| pair.1).unwrap_or("");
    let sample = if (if mode == "combination" {
        combination_index
    } else {
        i
    })
    .is_multiple_of(2)
    {
        MatchSample::Hit
    } else {
        MatchSample::Miss
    };
    let uri = if mode == "combination" && combo_target == Some("REQUEST_URI") {
        target_sample("REQUEST_URI", combo_operator, sample).0
    } else if mode == "mutation" {
        // Mutations descend from recursive_parent, whose stable predicates
        // require this exact request shape. Keep the baseline fixture coupled
        // to its parent so accepted mutations exercise a real branch rather
        // than being silently inert due to unrelated randomized input.
        "/fjord/alpha"
    } else if mode == "foundation" && i % 8 == 1 {
        // This fixture must satisfy its first rule so the TX read and effect execute.
        "/fjord/alpha"
    } else if mode == "foundation" && i % 8 == 6 {
        "/fjord/block"
    } else {
        r.pick(&["/", "/fjord/alpha", "/fjord/block?q=7", "/items?id=7"])
    };
    let method = if mode == "combination" && combo_target == Some("REQUEST_METHOD") {
        target_sample("REQUEST_METHOD", combo_operator, sample).0
    } else if mode == "mutation" {
        "GET"
    } else {
        match (mode, i % 8) {
            ("foundation", 0 | 7) => "GET",
            ("foundation", 5) => "POST",
            _ => r.pick(&["GET", "POST", "PUT", "HEAD"]),
        }
    };
    let fjord_header = if mode == "combination" && combo_target == Some("REQUEST_HEADERS:X-Fjord") {
        target_sample("REQUEST_HEADERS:X-Fjord", combo_operator, sample).0
    } else if mode == "foundation" && i % 8 == 4 {
        "alpha"
    } else {
        r.pick(&["alpha", "beta", "FJORD"])
    };
    let body = if mode == "combination" && matches!(combo_target, Some("ARGS" | "REQUEST_BODY")) {
        target_sample(combo_target.unwrap_or("ARGS"), combo_operator, sample).0
    } else if mode == "foundation" && i % 8 == 5 {
        "alpha=1"
    } else {
        r.pick(&["alpha=1", "q=fjord", "", "x=GET"])
    };
    let tx_value = if mode == "combination" && combo_target == Some("TX:fjord") {
        if matches!(sample, MatchSample::Hit) {
            7
        } else {
            2
        }
    } else {
        7
    };
    let tx = format!(
        "{{\"method\":{},\"uri\":{},\"request_headers\":[[\"X-Fjord\",{}],[\"X-Fjord\",\"beta\"],[\"Content-Type\",\"application/x-www-form-urlencoded\"]],\"request_body\":[{}],\"status\":{},\"response_headers\":[[\"X-Fjord\",{}]],\"response_body\":[{}]}}",
        quoted(method),
        quoted(uri),
        quoted(fjord_header),
        quoted(body),
        if mode == "combination"
            && combo_target == Some("RESPONSE_STATUS")
            && matches!(sample, MatchSample::Hit)
        {
            418
        } else {
            200
        },
        quoted(
            if mode == "combination" && matches!(combo_target, Some("RESPONSE_HEADERS:X-Fjord")) {
                target_sample("RESPONSE_HEADERS:X-Fjord", combo_operator, sample).0
            } else {
                "alpha"
            }
        ),
        quoted(
            if mode == "combination" && combo_target == Some("RESPONSE_BODY") {
                target_sample("RESPONSE_BODY", combo_operator, sample).0
            } else {
                "synthetic response"
            }
        )
    );
    let config = if mode == "combination" && combo_target == Some("TX:fjord") {
        format!(
            "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecAction \"id:929999,phase:1,pass,setvar:tx.fjord={tx_value}\"\n"
        )
    } else {
        "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\n".to_owned()
    };
    Generated {
        rules: format!("{}{}\n", config, rule),
        tx,
        id: format!("fjord-{seed:016x}-{i:016x}"),
        derivation,
    }
}
fn render_case_profile(generated: &Generated, portable: bool) -> String {
    // Keep the paired fixture even for rejection-oriented mutants: some
    // mutations remain loadable, and must still be runnable by batch clients.
    let probes = if portable {
        "[\"TX:fjord\"]"
    } else {
        "[\"TX:fjord\",\"TX:count\",\"TX:flag\",\"TX:score\",\"INBOUND_DATA_ERROR\"]"
    };
    let (rules, tx) = if portable {
        // A seed/index-derived 64-bit token is both the exact operator
        // argument and the paired URI value. This variable is host-provided.
        let token = generated.id.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            h.wrapping_mul(0x100000001b3) ^ u64::from(b)
        });
        let matched = token.is_multiple_of(2);
        let token_path = format!("/fjord-token-{token:016x}");
        let transaction_path = if matched {
            token_path.clone()
        } else {
            format!("/fjord-miss-{token:016x}")
        };
        let mut tx = generated.tx.clone();
        if let Some(start) = tx.find("\"uri\":\"") {
            let value_start = start + 7;
            if let Some(end_rel) = tx[value_start..].find('"') {
                tx.replace_range(value_start..value_start + end_rel, &transaction_path);
            }
        }
        let rule = format!(
            "SecRule REQUEST_URI \"@streq {token_path}\" \"id:{PORTABLE_RULE_ID},phase:1,pass,log,setvar:tx.fjord={token}\"\n"
        );
        // Preserve configuration directives first, but run the portable
        // observation before any generated phase-1 action can disrupt.
        let insertion = generated
            .rules
            .find("SecRule ")
            .or_else(|| generated.rules.find("SecAction "));
        let rules = insertion
            .map(|offset| {
                format!(
                    "{}{rule}{}",
                    &generated.rules[..offset],
                    &generated.rules[offset..]
                )
            })
            .unwrap_or_else(|| format!("{rule}{}", generated.rules));
        (rules, tx)
    } else {
        (generated.rules.clone(), generated.tx.clone())
    };
    format!(
        "{{\"v\":1,\"id\":{},\"rules\":{},\"transactions\":[{}],\"probes\":{}}}",
        quoted(&generated.id),
        quoted(&rules),
        tx,
        probes
    )
}
// This ID is outside every generated interval; see the disjointness test.
const PORTABLE_RULE_ID: u32 = 900_000;
#[cfg(test)]
fn render_case(generated: &Generated) -> String {
    render_case_profile(generated, false)
}
#[cfg(test)]
fn case(seed: u64, mode: &str, i: u64) -> String {
    render_case(&generation(seed, mode, i))
}
fn run() -> Result<(), String> {
    let (mut seed, mut count, mut offset, mut mode, mut trace_path, mut portable) =
        (None, None, 0u64, None, None, false);
    let mut a = env::args().skip(1);
    if env::args().nth(1).as_deref() == Some("--help") {
        println!(
            "fjord-generator --seed <u64> --count <n> --mode grammar|combination|mutation|mixed|foundation [--offset <n>] [--trace <path>] [--profile portable]"
        );
        return Ok(());
    }
    while let Some(k) = a.next() {
        if k == "--profile" {
            let v = a.next().ok_or("missing value for --profile")?;
            if v != "portable" {
                return Err(format!("invalid profile {v}"));
            }
            portable = true;
            continue;
        }
        let v = a.next().ok_or_else(|| format!("missing value for {k}"))?;
        match k.as_str() {
            "--seed" => seed = Some(v.parse::<u64>().map_err(|e| e.to_string())?),
            "--count" => count = Some(v.parse::<u64>().map_err(|e| e.to_string())?),
            "--offset" => {
                offset = v
                    .parse()
                    .map_err(|e: std::num::ParseIntError| e.to_string())?
            }
            "--trace" => trace_path = Some(v),
            "--mode"
                if ["grammar", "combination", "mutation", "mixed", "foundation"]
                    .contains(&v.as_str()) =>
            {
                mode = Some(v)
            }
            _ => return Err(format!("invalid argument/value {k} {v}")),
        }
    }
    let seed = seed.ok_or("--seed required")?;
    let count = count.ok_or("--count required")?;
    let mode = mode.ok_or("--mode required")?;
    let end = offset.checked_add(count).ok_or("range overflow")?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut trace = trace_path
        .map(|path| std::fs::File::create(path).map(io::BufWriter::new))
        .transpose()
        .map_err(|e| e.to_string())?;
    for i in offset..end {
        let m = if mode == "mixed" {
            ["grammar", "combination", "mutation"][(i % 3) as usize]
        } else {
            &mode
        };
        if let Some(file) = trace.as_mut() {
            let generated = generation(seed, m, i);
            let rendered = render_case_profile(&generated, portable);
            // Emit the same bytes to stdout and derive the sidecar from that
            // single construction; never generate an unrelated witness.
            out.write_all(rendered.as_bytes())
                .map_err(|e| e.to_string())?;
            out.write_all(b"\n").map_err(|e| e.to_string())?;
            writeln!(
                file,
                "{{\"id\":{},\"index\":{},\"mode\":{},\"derivation\":{}}}",
                quoted(&format!("fjord-{seed:016x}-{i:016x}")),
                i,
                quoted(m),
                generated
                    .derivation
                    .as_ref()
                    .map(trace_node_json)
                    .unwrap_or_else(|| "null".to_owned())
            )
            .map_err(|e| e.to_string())?;
        } else {
            writeln!(
                out,
                "{}",
                render_case_profile(&generation(seed, m, i), portable)
            )
            .map_err(|e| e.to_string())?;
        }
    }
    out.flush().map_err(|e| e.to_string())
}

fn trace_node_json(node: &grammar::DerivationNode) -> String {
    format!(
        "{{\"production\":{},\"alternative\":{},\"emitted\":{},\"children\":[{}]}}",
        quoted(node.production),
        node.alternative,
        quoted(&node.emitted),
        node.children
            .iter()
            .map(trace_node_json)
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn main() {
    if let Err(e) = run() {
        eprintln!("fjord: {e}");
        std::process::exit(2)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shard_reproduces() {
        let whole = (8..15).map(|i| case(9, "mixed", i)).collect::<Vec<_>>();
        let shard = (10..13).map(|i| case(9, "mixed", i)).collect::<Vec<_>>();
        assert_eq!(shard, whole[2..5]);
    }

    // IDs are metadata: compare semantic payload rather than letting a random
    // id make otherwise identical cases appear distinct.
    fn without_rule_ids(rules: &str) -> String {
        rules
            .split_inclusive('\n')
            .map(|line| {
                let mut out = String::new();
                let mut rest = line;
                while let Some(start) = rest.find("id:") {
                    out.push_str(&rest[..start]);
                    let after = &rest[start + 3..];
                    let end = after.find([',', '"']).unwrap_or(after.len());
                    rest = &after[end..];
                }
                out.push_str(rest);
                out
            })
            .collect()
    }

    #[test]
    fn portable_mixed_cases_have_semantic_diversity_after_id_stripping() {
        let cases = (0..18)
            .map(|i| {
                generation(
                    0x91a2,
                    ["grammar", "combination", "mutation"][(i % 3) as usize],
                    i,
                )
            })
            .collect::<Vec<_>>();
        let rules = cases
            .iter()
            .map(|g| without_rule_ids(&g.rules))
            .collect::<std::collections::HashSet<_>>();
        let transactions = cases
            .iter()
            .map(|g| g.tx.clone())
            .collect::<std::collections::HashSet<_>>();
        assert!(rules.len() > 10, "rules should vary beyond metadata");
        assert!(
            transactions.len() > 4,
            "paired synthetic values should vary"
        );
        for generated in &cases {
            let encoded = render_case_profile(generated, true);
            assert!(encoded.contains("\"probes\":[\"TX:fjord\"]"));
            assert!(!encoded.contains("TX:count"));
        }
    }

    #[test]
    fn portable_pairing_has_seeded_64_bit_tokens_and_real_hit_miss_inputs() {
        let mut hits = 0;
        let mut misses = 0;
        let mut distinct = std::collections::HashSet::new();
        for seed in [1, 42, 0xfeed_beef, u64::MAX] {
            for i in 0..48 {
                let generated = generation(seed, "combination", i);
                let encoded = render_case_profile(&generated, true);
                let token = generated.id.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                    h.wrapping_mul(0x100000001b3) ^ u64::from(b)
                });
                let needle = format!("/fjord-token-{token:016x}");
                assert!(encoded.contains(&format!("@streq {needle}")));
                assert!(encoded.contains(&format!("setvar:tx.fjord={token}")));
                let has_hit = encoded.contains(&format!("\"uri\":\"{needle}\""));
                if has_hit {
                    hits += 1;
                } else {
                    misses += 1;
                }
                distinct.insert(token);
            }
        }
        assert!(
            hits > 0 && misses > 0,
            "both predicate outcomes are required"
        );
        assert!(distinct.len() > 100, "tokens must vary beyond rule IDs");
    }

    #[test]
    fn portable_marker_id_is_disjoint_from_all_generator_intervals() {
        let marker = PORTABLE_RULE_ID;
        assert!(!(930_000..990_000).contains(&marker));
        assert_ne!(marker, 929_999); // TX initialization rule ID.
        for mode in ["grammar", "combination", "mutation", "mixed", "foundation"] {
            for seed in [0, 1, 42, u64::MAX] {
                for i in 0..256 {
                    let rules = generation(seed, mode, i).rules;
                    assert!(!rules.contains(&format!("id:{marker},")));
                }
            }
        }
    }

    #[test]
    fn sidecar_is_reproducible_and_does_not_change_case_identity() {
        assert_eq!(case(42, "grammar", 8), case(42, "grammar", 8));
        let node = grammar::derive_composed(8, 1_000_008, 3).unwrap();
        assert_eq!(trace_node_json(&node), trace_node_json(&node));
        assert!(trace_node_json(&node).contains("\"alternative\""));
    }
    #[test]
    fn official_chain_trace_links_head_actions_child_and_negative_variation() {
        let positive = official_chain(0, 930001).unwrap();
        let negative = official_chain(1, 930001).unwrap();
        assert_ne!(positive.emitted, negative.emitted);
        assert_eq!(positive.children[0].production, "act");
        assert_eq!(positive.children[1].production, "variables_may_be_quoted");
        for node in [&positive, &negative] {
            assert!(node.emitted.contains("id:930001,phase:1,chain,pass,log"));
            assert!(node.emitted.contains("\n SecRule REQUEST_URI"));
            assert!(!node.emitted.lines().nth(1).unwrap().contains("id:"));
        }
    }
    #[test]
    fn generated_derivation_is_a_path_into_the_same_rendered_case() {
        let generated = (0..100)
            .map(|i| generation(42, "grammar", i))
            .find(|g| g.derivation.is_some())
            .expect("grammar sample includes a composed derivation");
        let node = generated.derivation.as_ref().expect("selected above");
        let start = generated
            .rules
            .find(&node.emitted)
            .expect("trace root is in output rules bytes");
        let end = start + node.emitted.len();
        assert_eq!(&generated.rules[start..end], node.emitted);
        assert!(render_case(&generated).contains(&quoted(&generated.rules)));
    }
    #[test]
    fn modes_have_substantive_variants() {
        for m in ["grammar", "combination", "mutation", "foundation"] {
            let a = case(4, m, 1);
            assert!(a.contains("\"rules\""));
            assert!(a.contains("\"transactions\""));
        }
    }
    #[test]
    fn every_mutation_retains_its_paired_synthetic_transaction() {
        for i in 0..32 {
            assert!(case(7, "mutation", i).contains("\"transactions\":[{"));
        }
    }

    #[test]
    fn mutation_categories_never_degenerate_to_the_original_parent() {
        assert_eq!(MUTATION_CATEGORIES.len(), 16);
        assert_eq!(
            MUTATION_CATEGORIES
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            16
        );
        for category in 0..16 {
            let parent = recursive_parent(category, 930001);
            let mutant = mutate_parent(&parent, category);
            assert_ne!(mutant, parent, "mutation category {category} was a no-op");
        }
    }

    #[test]
    fn each_mutation_category_changes_a_varied_recursive_parent() {
        for parent_index in [0, 3, 19, 257, 4095] {
            let parent = recursive_parent(parent_index, 930123);
            for category in 0..16 {
                assert_ne!(
                    mutate_parent(&parent, category),
                    parent,
                    "mutation category {category} was a no-op on parent {parent_index}"
                );
            }
        }
    }
    #[test]
    fn foundation_pairs_tx_writer_reader_and_effect_in_one_case() {
        let generated = case(7, "foundation", 1);
        let rules = generated
            .split("\"transactions\"")
            .next()
            .unwrap_or_default();
        assert!(rules.contains("setvar:tx.fjord=1"));
        assert!(rules.contains("TX:fjord"));
        assert!(rules.contains("@streq 1"));
        assert!(rules.contains("deny,status:403"));
        assert!(generated.contains("\"transactions\":[{"));
        assert!(generated.contains("\"uri\":\"/fjord/alpha\""));
    }
    #[test]
    fn foundation_inputs_trigger_their_condition_families() {
        let method = case(5, "foundation", 0);
        let chain = case(5, "foundation", 5);
        let uri = case(5, "foundation", 6);
        let header = case(5, "foundation", 4);
        assert!(method.contains("\"method\":\"GET\""));
        assert!(chain.contains("\"method\":\"POST\""));
        assert!(chain.contains("alpha=1"));
        assert!(uri.contains("/fjord/block"));
        assert!(header.contains("\"X-Fjord\",\"alpha\""));
        let rejection = case(5, "foundation", 8);
        assert!(rejection.contains("phase:9"));
        assert!(rejection.contains("\"transactions\":[{"));
    }
    #[test]
    fn mutation_cases_are_single_deltas_from_a_valid_shaped_parent() {
        let parent = generation(17, "mutation", 0).rules;
        let operator = generation(17, "mutation", 1).rules;
        let phase = generation(17, "mutation", 2).rules;
        assert!(parent.starts_with("SecRuleEngine On"));
        assert_ne!(parent, operator);
        assert!(phase.contains("phase:9"));
        assert!(operator.contains("SecRule"));
        assert!(phase.contains("id:"));
        let last = generation(17, "mutation", 16).rules;
        assert!(last.contains("\\\n") || last.contains("SecRule"));
    }

    #[test]
    fn mutation_transactions_satisfy_recursive_parent_predicates() {
        for index in 0..64 {
            let generated = case(0x5eed, "mutation", index);
            assert!(generated.contains("\"method\":\"GET\""));
            assert!(generated.contains("\"uri\":\"/fjord/alpha\""));
            assert!(generated.contains("\"transactions\":[{"));
        }
    }
    #[test]
    fn independent_parameters_change_case_content() {
        assert_ne!(case(1, "grammar", 2), case(2, "grammar", 2));
        assert_ne!(case(1, "grammar", 2), case(1, "combination", 2));
    }
    #[test]
    fn json_escapes() {
        assert_eq!(quoted("a\n\"b"), "\"a\\n\\\"b\"");
    }
    #[test]
    fn sequence_has_more_than_cosmetic_variation() {
        assert_ne!(case(1, "grammar", 1), case(1, "grammar", 2));
    }
    #[test]
    fn recursive_chain_members_obey_v317_disruptive_action_rules() {
        let rules = (0..32)
            .map(|i| recursive_parent(i, 930001))
            .find(|text| text.contains(",chain\""))
            .expect("sample includes a recursive chain witness");
        let members = rules
            .lines()
            .filter(|line| line.trim_start().starts_with("SecRule "));
        assert!(members.into_iter().any(|line| {
            line.contains("t:none") && !line.contains(",pass") && !line.contains(",deny")
        }));
    }

    #[test]
    fn grammar_expands_nested_production_families_and_cycles_them() {
        let cases = (0..1600)
            .map(|i| generation(12, "grammar", i).rules)
            .collect::<Vec<_>>();
        assert!(cases.iter().any(|s| s.contains("SecAction")));
        assert!(cases.iter().any(|s| s.contains(",chain\"")));
        assert!(cases.iter().any(|s| s.contains("SecMarker")));
        assert!(cases.iter().any(|s| s.contains("!@streq")));
        assert!(cases.iter().any(|s| s.contains("ARGS|!ARGS:password")));
        let unique = cases.iter().collect::<std::collections::HashSet<_>>().len();
        assert!(unique > 500, "grammar output variants={unique}");
    }

    #[test]
    fn composed_derivation_trace_names_emitted_official_alternatives_and_bounds_depth() {
        let shallow = grammar::derive_composed(18, 930001, 0).expect("reachable witness closure");
        let deep = grammar::derive_composed(18, 930001, 4).expect("reachable witness closure");
        assert!(shallow.children.is_empty());
        assert!(!deep.children.is_empty());
        fn check(node: &grammar::DerivationNode) {
            assert!(
                grammar::classify_alternative(node.alternative)
                    == Some(grammar::AlternativeClass::ConcreteWitness)
            );
            assert_eq!(
                grammar::source_alternative(node.alternative).map(|x| x.0),
                Some(node.production)
            );
            assert!(!node.emitted.is_empty());
            for child in &node.children {
                check(child);
            }
        }
        check(&deep);
    }

    #[test]
    fn combination_walks_dimensions_systematically() {
        let at_start = generation(0, "combination", 0).rules;
        let next_variable = generation(0, "combination", 4).rules;
        let next_operator_block = generation(0, "combination", 20).rules;
        assert!(at_start.contains("SecRule REQUEST_METHOD"));
        assert!(next_variable.contains("SecRule REQUEST_URI"));
        assert_ne!(at_start, next_operator_block);
    }

    #[test]
    fn combination_seed_rotates_semantic_cycle_and_keeps_shards_stable() {
        let seed_a = generation(0, "combination", 0).rules;
        let seed_b = generation(1, "combination", 0).rules;
        assert_ne!(seed_a, seed_b);
        let whole = (100..120)
            .map(|i| case(391, "combination", i))
            .collect::<Vec<_>>();
        let shard = (107..113)
            .map(|i| case(391, "combination", i))
            .collect::<Vec<_>>();
        assert_eq!(shard, whole[7..13]);
    }

    #[test]
    fn response_combination_pairs_stage_values_with_legal_phases() {
        let header_index = COMBINATION_PAIRS
            .iter()
            .position(|(target, _)| *target == "RESPONSE_HEADERS:X-Fjord")
            .expect("response header pair is present");
        let body_index = COMBINATION_PAIRS
            .iter()
            .position(|(target, _)| *target == "RESPONSE_BODY")
            .expect("response body pair is present");
        let header_rule = generation(0, "combination", header_index as u64).rules;
        let body_rule = generation(0, "combination", body_index as u64).rules;
        let header_case = case(0, "combination", header_index as u64);
        let body_case = case(0, "combination", body_index as u64);
        assert!(header_rule.contains("phase:4"));
        assert!(body_rule.contains("phase:4"));
        assert!(header_case.contains("\"response_headers\":[[\"X-Fjord\",\"alpha\"]]"));
        assert!(body_case.contains("\"response_body\":[\"alpha\"]"));
    }

    #[test]
    fn combination_advances_transform_then_action_radices() {
        let first = generation(0, "combination", 0).rules;
        let next_transform = generation(0, "combination", COMBINATION_PAIRS.len() as u64).rules;
        let next_action =
            generation(0, "combination", (COMBINATION_PAIRS.len() * 18 * 3) as u64).rules;
        assert!(first.contains("t:none"));
        assert!(next_transform.contains("t:lowercase"));
        assert!(next_action.contains("deny,status:403"));
    }

    #[test]
    fn combination_uses_phase_compatible_target_families() {
        let request = generation(0, "combination", 0).rules;
        let body = generation(0, "combination", 11).rules;
        let response = generation(0, "combination", 16).rules;
        assert!(request.contains("REQUEST_METHOD") && request.contains("phase:1"));
        assert!(body.contains("ARGS") && body.contains("phase:1"));
        let request_body = generation(0, "combination", 14).rules;
        assert!(request_body.contains("REQUEST_BODY") && request_body.contains("phase:2"));
        assert!(response.contains("RESPONSE_STATUS") && response.contains("phase:3"));
    }

    #[test]
    fn paired_request_fixtures_respect_operator_hit_and_miss_semantics() {
        assert_eq!(
            target_sample("REQUEST_METHOD", "@within GET POST", MatchSample::Hit).0,
            "GET"
        );
        assert_eq!(
            target_sample("REQUEST_METHOD", "@within GET POST", MatchSample::Miss).0,
            "TRACE"
        );
        assert_eq!(
            target_sample("REQUEST_METHOD", "@rx ^(GET|POST)$", MatchSample::Miss).0,
            "TRACE"
        );
        assert_eq!(
            target_sample("REQUEST_METHOD", "!@streq TRACE", MatchSample::Hit).0,
            "GET"
        );
        assert_eq!(
            target_sample("ARGS", "@contains alpha", MatchSample::Hit).0,
            "x=alpha"
        );
        assert_eq!(
            target_sample("ARGS", "@contains alpha", MatchSample::Miss).0,
            "x=omega"
        );
        assert_eq!(
            target_sample("ARGS", "@pm alpha beta", MatchSample::Hit).0,
            "alpha beta"
        );
    }

    #[test]
    fn tx_combination_fixture_pairs_hit_and_miss_with_matching_seed_value() {
        let hit = generation(0, "combination", 22);
        let miss = generation(0, "combination", 23);
        let (hit_rules, hit_tx) = (hit.rules, hit.tx);
        let (miss_rules, miss_tx) = (miss.rules, miss.tx);
        assert!(hit_rules.contains("setvar:tx.fjord=7"));
        assert!(miss_rules.contains("setvar:tx.fjord=2"));
        assert!(hit_rules.contains("@eq 7") || hit_rules.contains("@streq 7"));
        assert!(miss_rules.contains("@eq 7") || miss_rules.contains("@streq 7"));
        assert!(hit_tx.contains("\"status\":200"));
        assert!(miss_tx.contains("\"status\":200"));
    }

    #[test]
    fn generated_grammar_reaches_each_mapped_production_family() {
        let samples = (0..2500)
            .map(|i| generation(0x5eed, "grammar", i).rules)
            .collect::<Vec<_>>();
        for marker in [
            "SecRule ",
            "SecAction ",
            "SecMarker ",
            ",chain\"",
            "|!ARGS:",
            "!@streq",
        ] {
            assert!(
                samples.iter().any(|s| s.contains(marker)),
                "unreachable expansion marker {marker}"
            );
        }
    }

    #[test]
    fn source_alternative_ledger_is_total_and_does_not_overclaim_fallbacks() {
        use grammar::AlternativeClass::{
            ConcreteWitness, KnownReferenceReject, NeedsResource, Unsupported,
        };
        let mut counts = [0usize; 4];
        for ordinal in 0..grammar::INVENTORY.iter().map(|(_, n)| n).sum::<usize>() {
            let class = grammar::classify_alternative(ordinal)
                .expect("each extracted source alternative is classified");
            counts[match class {
                ConcreteWitness => 0,
                KnownReferenceReject => 1,
                NeedsResource => 2,
                Unsupported => 3,
            }] += 1;
            if class != ConcreteWitness {
                assert!(grammar::derive_source_alternative(ordinal, 930001).is_none());
            }
        }
        assert!(counts[0] > 0 && counts[1] > 0 && counts[3] > 0);
        assert_eq!(counts.iter().sum::<usize>(), 459);
    }
}

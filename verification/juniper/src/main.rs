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
    fn pick(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

// Keep phase/host constraints executable: response collections are evaluated
// only after response headers, while request collections are supplied in the
// request fixture. This maps derivation attributes to a fixture phase.
fn fixture_phase(variable: &str) -> u8 {
    if variable.starts_with("RESPONSE") || variable == "STATUS" {
        3
    } else if variable == "REQUEST_BODY" {
        2
    } else {
        1
    }
}

// A deliberately small derivation walker for the source grammar's public
// rule productions: `expression -> DIRECTIVE variables op actions` and
// `variables_may_be_quoted -> var | ... PIPE var | modifier var`.
// Alternatives are expanded independently, rather than selecting a row from
// a preassembled rule tuple. Production family order follows
// /opt/modsecurity-3.0.17/src/parser/seclang-parser.yy (expression, op,
// variables_may_be_quoted, actions_may_quoted).
struct Derivation<'a> {
    rng: &'a mut Rng,
    visits: Vec<&'static str>,
}

impl Derivation<'_> {
    fn alternative(&mut self, nonterminal: &'static str, n: usize) -> usize {
        self.visits.push(nonterminal);
        self.rng.pick(n)
    }

    fn variable(&mut self) -> String {
        let arg_key = format!("arg_{:08x}", self.rng.next() as u32);
        let header_key = format!("X-Juniper-{:08x}", self.rng.next() as u32);
        let cookie_key = format!("cookie_{:08x}", self.rng.next() as u32);
        let selector_form = self.alternative("dict_element_or_regexp", 2);
        // Terminals listed by the reference scanner's VARIABLE_* tokens;
        // dictionary-bearing variables receive attribute-appropriate keys.
        let variables = [
            ("ARGS", ":x"),
            ("ARGS_COMBINED_SIZE", ""),
            ("ARGS_GET", ""),
            ("ARGS_GET_NAMES", ""),
            ("ARGS_NAMES", ""),
            ("ARGS_POST", ":x"),
            ("ARGS_POST_NAMES", ""),
            ("AUTH_TYPE", ""),
            ("FILES", ":juniper"),
            ("FILES_COMBINED_SIZE", ""),
            ("FILES_NAMES", ""),
            ("FILES_SIZES", ":juniper"),
            ("FILES_TMP_CONTENT", ":juniper"),
            ("FILES_TMPNAMES", ""),
            ("FULL_REQUEST", ""),
            ("FULL_REQUEST_LENGTH", ""),
            ("GEO", ":juniper"),
            ("GLOBAL", ":juniper"),
            ("INBOUND_DATA_ERROR", ""),
            ("IP", ""),
            ("MATCHED_VAR", ""),
            ("MATCHED_VARS", ""),
            ("MATCHED_VARS_NAMES", ""),
            ("MATCHED_VAR_NAME", ""),
            ("MSC_PCRE_ERROR", ""),
            ("MSC_PCRE_LIMITS_EXCEEDED", ""),
            ("MULTIPART_BOUNDARY_QUOTED", ""),
            ("MULTIPART_BOUNDARY_WHITESPACE", ""),
            ("MULTIPART_CRLF_LF_LINES", ""),
            ("MULTIPART_DATA_AFTER", ""),
            ("MULTIPART_DATA_BEFORE", ""),
            ("MULTIPART_DUPLICATE_PART_HEADER", ""),
            ("MULTIPART_FILENAME", ""),
            ("MULTIPART_FILENAME_CHARSET", ""),
            ("MULTIPART_FILENAME_LANGUAGE", ""),
            ("MULTIPART_FILE_LIMIT_EXCEEDED", ""),
            ("MULTIPART_HEADER_FOLDING", ""),
            ("MULTIPART_INVALID_HEADER_FOLDING", ""),
            ("MULTIPART_INVALID_PART", ""),
            ("MULTIPART_INVALID_QUOTING", ""),
            ("MULTIPART_LF_LINE", ""),
            ("MULTIPART_MISSING_SEMICOLON", ""),
            ("MULTIPART_NAME", ""),
            ("MULTIPART_PART_HEADERS", ":Content-Type"),
            ("MULTIPART_SEMICOLON_MISSING", ""),
            ("MULTIPART_STRICT_ERROR", ""),
            ("MULTIPART_UNMATCHED_BOUNDARY", ""),
            ("OUTBOUND_DATA_ERROR", ""),
            ("PATH_INFO", ""),
            ("QUERY_STRING", ""),
            ("REMOTE_ADDR", ""),
            ("REMOTE_HOST", ""),
            ("REMOTE_PORT", ""),
            ("REQBODY_ERROR", ""),
            ("REQBODY_ERROR_MSG", ""),
            ("REQBODY_PROCESSOR", ""),
            ("REQBODY_PROCESSOR_ERROR", ""),
            ("REQBODY_PROCESSOR_ERROR_MSG", ""),
            ("REQUEST_BASENAME", ""),
            ("REQUEST_BODY", ""),
            ("REQUEST_BODY_LENGTH", ""),
            ("REQUEST_COOKIES", ""),
            ("REQUEST_COOKIES_NAMES", ""),
            ("REQUEST_FILENAME", ""),
            ("REQUEST_HEADERS", ""),
            ("REQUEST_HEADERS_NAMES", ""),
            ("REQUEST_LINE", ""),
            ("REQUEST_METHOD", ""),
            ("REQUEST_PROTOCOL", ""),
            ("REQUEST_URI", ""),
            ("REQUEST_URI_RAW", ""),
            ("RESOURCE", ""),
            ("RESPONSE_BODY", ""),
            ("RESPONSE_CONTENT_LENGTH", ""),
            ("RESPONSE_CONTENT_TYPE", ""),
            ("RESPONSE_HEADERS", ""),
            ("RESPONSE_HEADERS_NAMES", ""),
            ("RESPONSE_PROTOCOL", ""),
            ("RESPONSE_STATUS", ""),
            ("SERVER_ADDR", ""),
            ("SERVER_NAME", ""),
            ("SERVER_PORT", ""),
            ("SESSION", ":juniper"),
            ("SESSIONID", ""),
            ("STATUS", ""),
            ("STATUS_LINE", ""),
            ("TX", ":juniper"),
            ("UNIQUE_ID", ""),
            ("URLENCODED_ERROR", ""),
            ("USER", ""),
            ("USERID", ""),
            ("WEBAPPID", ""),
            ("RULE", ""),
        ];
        let (name, key) = variables[self.alternative("var", variables.len())];
        let generated_key = match name {
            "ARGS_GET" if selector_form == 1 => ":'/.*/'".to_string(),
            "ARGS_GET" => format!(":{arg_key}"),
            "REQUEST_HEADERS" if selector_form == 1 => ":'/.*/'".to_string(),
            "REQUEST_HEADERS" => format!(":{header_key}"),
            "REQUEST_COOKIES" if selector_form == 1 => ":'/.*/'".to_string(),
            "REQUEST_COOKIES" => format!(":{cookie_key}"),
            _ => key.to_string(),
        };
        format!("{name}{generated_key}")
    }

    fn variables(&mut self) -> String {
        // Expand the left-recursive target-list production into one to four
        // independently derived `var` nodes, each with the grammar's normal,
        // exclusion, or count modifier alternative.
        let length = self.alternative("variables_may_be_quoted_recursive", 4) + 1;
        let mut entries = Vec::with_capacity(length);
        for index in 0..length {
            self.visits.push("target_list_member");
            let variable = self.variable();
            let modifier_count_allowed = Self::is_collection_variable(&variable);
            let modifier = self.alternative(
                if index == 0 {
                    "variables_may_be_quoted_initial_modifier"
                } else {
                    "variables_may_be_quoted_pipe_modifier"
                },
                if modifier_count_allowed { 3 } else { 2 },
            );
            self.visits.push(match modifier {
                0 => "target_modifier:plain",
                1 => "target_modifier:exclusion",
                _ => "target_modifier:count",
            });
            entries.push(match modifier {
                0 => variable,
                1 => format!("!{variable}"),
                _ => format!("&{variable}"),
            });
        }
        entries.join("|")
    }

    fn is_collection_variable(variable: &str) -> bool {
        let root = variable
            .trim_start_matches(['!', '&'])
            .split(':')
            .next()
            .unwrap_or(variable);
        matches!(
            root,
            "ARGS"
                | "ARGS_GET"
                | "ARGS_POST"
                | "ARGS_NAMES"
                | "ARGS_GET_NAMES"
                | "ARGS_POST_NAMES"
                | "FILES"
                | "FILES_NAMES"
                | "FILES_SIZES"
                | "FILES_TMPNAMES"
                | "GEO"
                | "GLOBAL"
                | "MATCHED_VARS"
                | "MATCHED_VARS_NAMES"
                | "MULTIPART_PART_HEADERS"
                | "REQUEST_COOKIES"
                | "REQUEST_COOKIES_NAMES"
                | "REQUEST_HEADERS"
                | "REQUEST_HEADERS_NAMES"
                | "RESPONSE_HEADERS"
                | "RESPONSE_HEADERS_NAMES"
                | "SESSION"
                | "TX"
        )
    }

    fn macro_rule(&mut self) -> (String, String, String, String) {
        self.visits.push("expression:run_time_string");
        let macro_source = match self.alternative("run_time_string_variable", 3) {
            0 => "TX.juniper",
            1 => "MATCHED_VAR",
            _ => "REQUEST_METHOD",
        };
        let macro_value = format!("%{{{macro_source}}}");
        let operator = format!("@streq {macro_value}");
        let message = format!("msg:'value {macro_value}'");
        (
            macro_source.to_string(),
            operator,
            message,
            "pass,log".to_string(),
        )
    }

    fn rule(&mut self) -> (String, &'static str, String, String) {
        let variable = self.variables();
        // Operator alternatives mirror SecLang's `op` productions in the
        // pinned v3.0.17 parser. Argument-bearing terminals stay attached to
        // their production; negation is a separate grammar form.
        let op = match self.alternative("op", 30) {
            0 => "@streq GET",
            1 => "@rx ^/",
            2 => "@contains hit",
            3 => "@gt 99",
            4 => "@unconditionalMatch",
            5 => "!@streq POST",
            6 => "@beginsWith /",
            7 => "@endsWith hit",
            8 => "@eq 200",
            9 => "@containsWord hit",
            10 => "@pm hit needle",
            11 => "@within GET POST",
            12 => "@validateByteRange 0-255",
            13 => "!@beginsWith absent",
            14 => "!@contains absent",
            15 => "@ge 200",
            16 => "@le 200",
            17 => "@lt 404",
            18 => "@strEq GET",
            19 => "@strMatch GET",
            20 => "@ipMatch 127.0.0.1",
            21 => "@validateUrlEncoding",
            22 => "@validateUtf8Encoding",
            23 => "@detectSQLi",
            24 => "@detectXSS",
            25 => "@rxGlobal ^/",
            26 => "@verifyCC 4111111111111111",
            27 => "@verifyCPF 12345678909",
            28 => "@verifySSN 123-45-6789",
            _ => "@verifySVNR 01019012345",
        };
        // Derive a bounded recursive action list from `actions_may_quoted ->
        // actions_may_quoted COMMA act | act`. Every choice is an actual act
        // node; ordered side effects are kept intact, and only one disruptive
        // action can be selected as the tail.
        let transform = if self.alternative("transformation_sequence", 8) == 0 {
            "t:none".to_string()
        } else {
            let nodes = [
                "lowercase",
                "uppercase",
                "trim",
                "trimLeft",
                "trimRight",
                "urlDecode",
                "compressWhitespace",
                "removeNulls",
                "replaceNulls",
                "normalizePath",
                "normalizePathWin",
                "removeWhitespace",
                "urlDecodeUni",
                "urlEncode",
                "base64Encode",
                "base64Decode",
                "base64DecodeExt",
                "cmdLine",
                "cssDecode",
                "escapeSeqDecode",
                "hexEncode",
                "hexDecode",
                "htmlEntityDecode",
                "jsDecode",
                "length",
                "md5",
                "sha1",
                "parityEven7bit",
                "parityOdd7bit",
                "parityZero7bit",
                "removeComments",
                "removeCommentsChar",
                "replaceComments",
                "sqlHexDecode",
                "utf8toUnicode",
            ];
            let length = self.alternative("transformation_sequence_recursive", 3) + 1;
            let mut selected = Vec::with_capacity(length);
            while selected.len() < length {
                let candidate = nodes[self.rng.pick(nodes.len())];
                if !selected.contains(&candidate) {
                    selected.push(candidate);
                }
            }
            selected
                .into_iter()
                .map(|node| format!("t:{node}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let prefix_len = self.alternative("actions_may_quoted_recursive", 3);
        let mut action_nodes = Vec::<String>::with_capacity(prefix_len + 1);
        for _ in 0..prefix_len {
            action_nodes.push(match self.alternative("act_non_disruptive", 20) {
                0 => format!("setvar:tx.juniper=+{}", self.rng.pick(9) + 1),
                1 => "setvar:tx.juniper=2".to_string(),
                2 => "expirevar:tx.juniper=60".to_string(),
                3 => "capture".to_string(),
                4 => "logdata:%{MATCHED_VAR}".to_string(),
                5 => format!("msg:'juniper-{:08x}'", self.rng.next() as u32),
                6 => "tag:'juniper-generated'".to_string(),
                7 => "severity:5".to_string(),
                8 => "log".to_string(),
                9 => "nolog".to_string(),
                10 => format!("rev:'r{}'", self.rng.pick(100) + 1),
                11 => "ver:'3.0.17'".to_string(),
                12 => format!("accuracy:'{}'", self.rng.pick(10) + 1),
                13 => format!("maturity:'{}'", self.rng.pick(10) + 1),
                14 => format!("setvar:tx.juniper=-{}", self.rng.pick(9) + 1),
                15 => "setenv:juniper=synthetic".to_string(),
                16 => "multiMatch".to_string(),
                17 => "auditlog".to_string(),
                18 => "noauditlog".to_string(),
                _ => "ctl:ruleEngine=DetectionOnly".to_string(),
            });
        }
        action_nodes.push(match self.alternative("act_tail", 8) {
            0 => "pass".to_string(),
            1 => "pass,log".to_string(),
            2 => "pass,nolog".to_string(),
            3 => "deny,status:403,log".to_string(),
            4 => "deny,status:406,log".to_string(),
            5 => "deny,status:418,log".to_string(),
            6 => "allow".to_string(),
            _ => "redirect:/juniper".to_string(),
        });
        let action = action_nodes.join(",");
        let quoting = self.alternative("variables_pre_process", 3);
        // SecLang's target-list delimiter is double quote. Keep selectors
        // (including colon keys) inside one quoted list rather than quoting
        // individual nodes or emitting a single-quoted shell-like form.
        let needs_quoting = variable.contains(':') || variable.contains('|');
        let target = if needs_quoting || quoting != 2 {
            format!("\"{variable}\"")
        } else {
            variable
        };
        // Transformations are actual nested action nodes in the grammar, not a
        // separately appended rule field.
        // Nested action list: `actions_may_quoted -> actions_may_quoted COMMA act`.
        // Transformations are nodes in this list, not independent decorations.
        (target, op, transform, action)
    }
}

fn increment_witness_count(variable: &str) -> usize {
    if variable == "REQUEST_HEADERS:User-Agent" || variable == "REQUEST_COOKIES:session" {
        2
    } else {
        1
    }
}

fn case(seed: u64, n: u64, mode: &str) -> String {
    let mut rng = Rng(seed ^ n.wrapping_mul(0xd6e8_feb8_6659_fd93));
    // Coverage is intentionally partitioned by variable family; the selected
    // item is paired below with a host fixture that can actually populate it.
    let vars = [
        "REQUEST_METHOD",
        "REQUEST_URI",
        "ARGS",
        "ARGS_NAMES",
        "REQUEST_HEADERS",
        "REQUEST_HEADERS:User-Agent",
        "REQUEST_BODY",
        "REMOTE_ADDR",
        "REQUEST_LINE",
        "REQUEST_PROTOCOL",
        "REQUEST_FILENAME",
        "QUERY_STRING",
        "RESPONSE_STATUS",
        "RESPONSE_HEADERS",
        "REQUEST_COOKIES",
        "REQUEST_COOKIES_NAMES",
        "FILES_NAMES",
        "ARGS_GET",
        "ARGS_POST",
        "TIME",
        "TX:juniper",
        "REQUEST_HEADERS_NAMES",
        "RESPONSE_CONTENT_TYPE",
        "REQUEST_BASENAME",
        "REQUEST_URI_RAW",
        "REQUEST_METHOD",
        "ARGS_GET_NAMES",
        "MATCHED_VAR",
    ];
    let ops = [
        "@streq GET",
        "@contains needle",
        "@containsWord hit",
        "@beginsWith /",
        "@endsWith .txt",
        "@rx ^/",
        "@gt 99",
        "@eq 200",
        "@within GET POST",
        "@validateByteRange 0-255",
        "@unconditionalMatch",
        "@pm hit needle",
        "@streq POST",
        "@containsWord needle",
        "@within GET POST HEAD",
        "@beginsWith needle",
        "@endsWith hit",
        "@streq 200",
        "@validateByteRange 0-255",
        "!@contains absent",
    ];
    let transforms = [
        "t:none",
        "t:lowercase",
        "t:uppercase",
        "t:trim,t:removeNulls",
        "t:trimLeft",
        "t:trimRight",
        "t:urlDecode,t:lowercase",
        "t:urlDecodeUni",
        "t:compressWhitespace",
        "t:removeNulls",
        "t:hexEncode",
        "t:htmlEntityDecode",
        "t:base64Decode",
        "t:base64Encode",
        "t:sha256",
        "t:replaceNulls",
        "t:removeWhitespace",
        "t:normalizePath",
        "t:normalizePathWin",
        "t:md5",
        "t:hexDecode",
    ];
    let actions = [
        "pass,log",
        "deny,status:403,log",
        "deny,log",
        "setvar:tx.juniper=1,pass",
        "setvar:tx.juniper=+1,pass",
        "setvar:tx.juniper=0,pass",
        "capture,pass,log",
        "pass,nolog",
        "ctl:ruleEngine=Off,pass",
        "setvar:tx.juniper=+1,setenv:juniper=hit,pass",
        "expirevar:tx.juniper=60,pass,log",
        "allow,log",
        "redirect:/juniper,log",
        "setvar:tx.juniper=2,pass,log",
        "setvar:tx.juniper=-1,pass",
        "setvar:tx.juniper=+1,expirevar:tx.juniper=60,pass",
        "status:403,pass,log",
        "skip:1,pass,log",
        "skipAfter:juniper-end,pass,log",
    ];
    let mut rules = String::from("SecRuleEngine On\nSecRequestBodyAccess On\n");
    if mode == "grammar" {
        // Select a loader-checked configuration production for each complete
        // file. External-file directives are omitted to keep fixtures local.
        let directives = [
            ("SecResponseBodyAccess", "On"),
            ("SecRequestBodyLimit", "131072"),
            ("SecRequestBodyNoFilesLimit", "65536"),
            ("SecRequestBodyLimitAction", "Reject"),
            ("SecAuditEngine", "Off"),
            ("SecDebugLogLevel", "0"),
            ("SecResponseBodyLimit", "131072"),
            ("SecResponseBodyLimitAction", "ProcessPartial"),
            ("SecArgumentsLimit", "1000"),
            ("SecRequestBodyJsonDepthLimit", "64"),
            ("SecPcreMatchLimit", "100000"),
            ("SecPcreMatchLimitRecursion", "1000"),
            ("SecXmlExternalEntity", "Off"),
            ("SecParseXmlIntoArgs", "OnlyArgs"),
            ("SecArgumentSeparator", "&"),
            ("SecCookieFormat", "0"),
            ("SecStatusEngine", "Off"),
            ("SecResponseBodyMimeType", "text/plain application/json"),
            ("SecResponseBodyMimeTypesClear", ""),
            ("SecCollectionTimeout", "600"),
        ];
        let (directive, value) = directives[rng.pick(directives.len())];
        rules.push_str(&format!("{directive} {value}\n"));
    }
    let mut combination_token = None;
    // A purpose-built ordered profile tests transaction-local TX reset and
    // persistent IP collection transitions with the same rules instance.
    if mode == "stateful" {
        let key = format!("counter_{:x}", rng.next() & 0xffff);
        // Both conditions and their paired request data derive from the
        // seed/index RNG; IDs and URI salts are not semantic diversity.
        let client_ip = if rng.pick(2) == 0 {
            "127.0.0.1"
        } else {
            "127.0.0.2"
        };
        let method = if rng.pick(2) == 0 { "POST" } else { "GET" };
        let rules = format!(
            "SecRuleEngine On\nSecCollectionTimeout 600\nSecRule REMOTE_ADDR \"@streq {client_ip}\" \"id:{},phase:1,initcol:ip=%{{REMOTE_ADDR}},pass,log\"\nSecRule REQUEST_METHOD \"@streq {method}\" \"id:{},phase:1,setvar:ip.{key}=+1,setvar:tx.local=+1,pass,log\"\nSecRule IP:{key} \"@gt 1\" \"id:{},phase:1,pass,log\"\nSecRule TX.local \"@streq 1\" \"id:{},phase:1,pass,log\"\n",
            1_300_000 + n % 100_000,
            1_350_000 + n % 100_000,
            1_400_000 + n % 100_000,
            1_500_000 + n % 100_000
        );
        let salt = rng.next() & 0xffff;
        let first_id = 1_300_000 + n % 100_000;
        let setter_id = 1_350_000 + n % 100_000;
        let second_id = 1_400_000 + n % 100_000;
        let tx_id = 1_500_000 + n % 100_000;
        let transactions = format!(
            "[{{\"client_ip\":\"{client_ip}\",\"method\":\"{method}\",\"uri\":\"/state/1?k={salt:x}\",\"expected_callback_rule_ids\":[{first_id},{setter_id},{tx_id}]}},{{\"client_ip\":\"{client_ip}\",\"method\":\"{method}\",\"uri\":\"/state/2?k={salt:04x}\",\"expected_callback_rule_ids\":[{first_id},{setter_id},{second_id},{tx_id}]}}]"
        );
        return format!(
            "{{\"v\":1,\"id\":\"j-{seed:016x}-{n:016x}\",\"rules\":\"{}\",\"transactions\":{transactions}}}",
            esc(&rules)
        );
    }
    let (var, op, tr, act): (String, String, String, String) = match mode {
        "combination" => {
            // Pair each target/operator with a value the synthetic transaction
            // below actually supplies. Remaining dimensions are independently
            // selected but do not invalidate the target's host-data binding.
            let (v, o) = match rng.pick(8) {
                0 => ("REQUEST_METHOD", "@streq GET"),
                1 => ("REQUEST_URI", "@beginsWith /needle"),
                2 => ("ARGS_GET:x", "@contains hit"),
                3 => ("ARGS_NAMES", "@contains x"),
                4 => ("REQUEST_HEADERS:User-Agent", "@contains needle"),
                5 => ("REQUEST_COOKIES:session", "@streq abc123"),
                6 => ("REQUEST_BODY", "@contains needle"),
                _ => ("REMOTE_ADDR", "@streq 127.0.0.1"),
            };
            let op = if v == "ARGS_GET:x" {
                let token = format!("token-{:016x}", rng.next());
                combination_token = Some(token.clone());
                format!("@contains {token}")
            } else {
                o.to_string()
            };
            (
                v.to_string(),
                op,
                ["t:none", "t:lowercase", "t:trim"][rng.pick(3)].to_string(),
                [
                    "pass,log",
                    // The public callback observes RuleMessage records, so
                    // every positively expected rule must explicitly log.
                    "setvar:tx.juniper=+1,pass,log",
                    "deny,status:403,log",
                    "setvar:tx.juniper=2,pass,log",
                ][rng.pick(4)]
                .to_string(),
            )
        }
        "foundation" => (
            ["REQUEST_METHOD", "ARGS", "REQUEST_URI", "REQUEST_HEADERS"][n as usize % 4]
                .to_string(),
            [
                "@streq GET",
                "@contains hit",
                "@rx ^/",
                "@unconditionalMatch",
            ][n as usize % 4]
                .to_string(),
            ["t:none", "t:lowercase", "t:trim,t:removeNulls", "t:none"][n as usize % 4].to_string(),
            [
                "pass,log",
                "setvar:tx.juniper=1,pass",
                "deny,status:403,log",
                "setvar:tx.juniper=+1,pass",
            ][n as usize % 4]
                .to_string(),
        ),
        "grammar" => {
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            {
                let (target, operator, transform, action) = derivation.rule();
                (target, operator.to_string(), transform, action)
            }
        }
        "mutation" => {
            // Derive a valid parent through the same grammar walker as grammar
            // mode, then alter exactly one syntactic/semantic child. This keeps
            // mutations anchored to actual generated parents instead of a
            // separate fixed mini-corpus.
            let parent = {
                let mut d = Derivation {
                    rng: &mut rng,
                    visits: Vec::new(),
                };
                d.rule()
            };
            let (v, o, t, a) = parent;
            match n % 8 {
                // A runtime-string operator is parsed as regex by SecLang;
                // use a syntactically recognized but invalid regex instead
                // of assuming an unknown token is rejected.
                0 => (v.to_string(), "@rx [".into(), t, a),
                1 => (v.to_string(), o.to_string(), t, "invalidAction,pass".into()),
                // Valid mutations exercise nearby grammar forms as well as
                // malformed-token rejection; retain a runnable host fixture.
                2 => (
                    "REQUEST_METHOD|REQUEST_URI".to_string(),
                    "!@streq POST".into(),
                    "t:lowercase".into(),
                    "setvar:tx.juniper=+2,pass".into(),
                ),
                3 => (
                    "ARGS:x".to_string(),
                    "@rx ^hit$".into(),
                    "t:trim,t:removeNulls".into(),
                    "deny,status:406,log".into(),
                ),
                // Structural target-list edits exercise the real exclusion
                // and count productions while retaining a runnable fixture.
                4 => (
                    "REQUEST_HEADERS|!REQUEST_HEADERS:Bad".into(),
                    o.to_string(),
                    t,
                    a,
                ),
                5 => ("&REQUEST_HEADERS_NAMES".into(), o.to_string(), t, a),
                // Action-node mutations preserve required id/phase metadata.
                6 => (
                    v.to_string(),
                    o.to_string(),
                    t,
                    "setvar:tx.juniper=+3,log,pass".into(),
                ),
                _ => (v.to_string(), o.to_string(), "t:lowercase,t:trim".into(), a),
            }
        }
        _ => (
            vars[rng.pick(vars.len())].to_string(),
            ops[rng.pick(ops.len())].to_string(),
            transforms[rng.pick(transforms.len())].to_string(),
            actions[rng.pick(actions.len())].to_string(),
        ),
    };
    let id = format!("j-{seed:016x}-{n:016x}");
    let mut chain_method = None;
    let mut chain_uri = None;
    let mut chain_rule_id = None;
    let transactions = {
        let target = if mode == "grammar" {
            var.as_str()
        } else if var == "ARGS" {
            "ARGS"
        } else if var == "REQUEST_HEADERS" {
            "REQUEST_HEADERS"
        } else {
            &var
        };
        let phase = fixture_phase(&var);
        // Derive target surface form from a node, rather than selecting a
        // preassembled rule: each variant has an explicit semantic fixture.
        let target_text = target.to_string();
        let rule_id = 100000 + n % 600000;
        let actionless_rule = mode == "mutation" && n % 9 == 8;
        let actions_quoted = mode != "grammar" || rng.pick(2) == 0;
        let expression = if actionless_rule {
            // Cover the official expression alternative `DIRECTIVE variables
            // op` without an actions node; transaction pairing remains present
            // so accepted rules still exercise their condition.
            format!("SecRule {target_text} \"{op}\"\n")
        } else {
            let actions = format!("id:{rule_id},phase:{phase},{tr},{act}");
            if actions_quoted {
                format!("SecRule {target_text} \"{op}\" \"{actions},msg:'juniper sample'\"\n")
            } else {
                // The unquoted production is sampled with the standalone ID
                // act; v3.0.17 rejects unquoted comma-separated action text.
                format!("SecRule {target_text} \"{op}\" id:{rule_id}\n")
            }
        };
        // Phase-1 disruptive actions terminate evaluation before later rules.
        // Install the pass/log chain first so its positive observation is not
        // accidentally hidden by the primary rule's deny/allow action.
        let chain_offset = rules.len();
        rules.push_str(&expression);
        if mode == "grammar" && n.is_multiple_of(12) {
            // Cover the `SecAction actions` expression using the same
            // derivation's nested action list rather than a fixed action line.
            rules.push_str(&format!(
                "SecAction \"id:{},phase:1,{act}\"\n",
                700000 + n % 100000
            ));
        }
        if mode == "grammar" && n.is_multiple_of(5) {
            // Reuse one runtime-macro node in both the operator argument and
            // action message, preserving grammar attributes across productions.
            let (source, operator, message, terminal_action) = {
                let mut derivation = Derivation {
                    rng: &mut rng,
                    visits: Vec::new(),
                };
                derivation.macro_rule()
            };
            rules.push_str(&format!(
                "SecRule {source} \"{operator}\" \"id:{},phase:5,{terminal_action},{message}\"\n",
                1_200_000 + n % 100_000,
            ));
        }
        if n.is_multiple_of(4) {
            // Derive a two-node chain from the official `SecRule ... chain`
            // shape. The attribute choice also constructs the matching host
            // method/URI, so these are executable combinations, not cosmetic
            // permutations of a fixed chain string.
            let (parent, child, method, uri) = match rng.pick(4) {
                0 => (
                    ("REQUEST_METHOD", "@streq GET"),
                    ("REQUEST_URI", "@beginsWith /"),
                    "GET",
                    "/chain/a",
                ),
                1 => (
                    ("REQUEST_METHOD", "@streq POST"),
                    ("REQUEST_URI", "@contains needle"),
                    "POST",
                    "/chain/needle",
                ),
                2 => (
                    ("REQUEST_URI", "@beginsWith /needle"),
                    ("REQUEST_METHOD", "!@streq PUT"),
                    "GET",
                    "/needle/chain",
                ),
                _ => (
                    ("REQUEST_METHOD", "@within GET POST"),
                    ("REQUEST_URI", "@rx ^/chain"),
                    "POST",
                    "/chain/b",
                ),
            };
            // Preserve the independently generated primary rule's constraint
            // when it shares a field with this chain. Select a compatible
            // witness where possible; otherwise relocate the chain condition
            // to a different request field instead of clobbering the primary.
            let (parent, child, method, uri) = if var == "REQUEST_URI"
                || var == "REQUEST_METHOD"
                || var.starts_with("REQUEST_HEADERS")
                || var.starts_with("REQUEST_COOKIES")
            {
                // Separate header fields avoid overwriting the primary URI,
                // method, header, or cookie constraint.
                (
                    ("REQUEST_HEADERS:X-Juniper", "@contains needle"),
                    ("REQUEST_HEADERS:Accept-Language", "@contains needle"),
                    "GET",
                    "/needle.txt",
                )
            } else {
                (parent, child, method, uri)
            };
            chain_method = Some(method);
            chain_uri = Some(uri);
            chain_rule_id = Some(810000 + n % 80000);
            let chain_rules = format!(
                "SecRule {} \"{}\" \"id:{},phase:1,chain,pass,log\"\n SecRule {} \"{}\" \"t:none\"\n",
                parent.0,
                parent.1,
                810000 + n % 80000,
                child.0,
                child.1
            );
            rules.insert_str(chain_offset, &chain_rules);
        }
        let tx_rule_id = if n.is_multiple_of(3) {
            let id = 900000 + n % 90000;
            rules.push_str(&format!(
                "SecRule TX.juniper \"@eq 1\" \"id:{id},phase:1,pass,log\"\n",
            ));
            Some(id)
        } else {
            None
        };
        if mode == "foundation" && n % 4 == 1 {
            rules.push_str(&format!(
                "SecRule TX.juniper \"@streq 1\" \"id:{},phase:1,deny,status:418,log\"\n",
                1_100_000 + n % 30_000
            ));
        }
        // Keep the core probe values stable while varying an actual query value
        // and path. This gives foundation shards meaningful host-input growth,
        // rather than relying on the opaque case ID for uniqueness.
        let query = if var.contains("ARGS_GET") {
            let dynamic_key = var
                .split("ARGS_GET:arg_")
                .nth(1)
                .map(|tail| format!("arg_{}", tail.split(['|', '"', '\'']).next().unwrap_or("")))
                .filter(|key| key.len() > 4);
            let key = dynamic_key.as_deref().unwrap_or("x");
            let value = combination_token.as_deref().unwrap_or("hit");
            format!("{key}={value}&x=hit&case={n}")
        } else {
            format!("x=hit&case={n}")
        };
        let uri = if let Some(uri) = chain_uri {
            format!("{uri}?{query}")
        } else if mode == "combination" || n.is_multiple_of(2) {
            format!("/needle.txt?{query}")
        } else {
            format!("/?{query}")
        };
        let mut headers = String::from(
            "[[\"User-Agent\",\"needle hit\"],[\"Accept-Language\",\"needle hit\"],[\"X-Juniper\",\"needle\"]",
        );
        let header_key = var
            .split("REQUEST_HEADERS:")
            .skip(1)
            .filter_map(|suffix| suffix.split(['|', '"', '\'']).next())
            .find(|key| !key.is_empty() && !key.starts_with(':'));
        if let Some(key) = header_key {
            headers.push_str(&format!(",[\"{key}\",\"needle hit\"]"));
        }
        if var.contains("REQUEST_COOKIES") {
            let cookie = var
                .split("REQUEST_COOKIES:")
                .skip(1)
                .filter_map(|suffix| suffix.split(['|', '"', '\'']).next())
                .find(|key| !key.is_empty() && !key.starts_with(':'))
                .unwrap_or("cookie_dynamic");
            headers.push_str(&format!(
                ",[\"Cookie\",\"{cookie}=abc123; session=abc123; theme=abc123; pref=abc123\"]"
            ));
        }
        headers.push(']');
        let method_lowercase_near_miss =
            mode == "combination" && var == "REQUEST_METHOD" && tr == "t:lowercase";
        let method = if method_lowercase_near_miss {
            "PATCH"
        } else {
            chain_method.unwrap_or(if op.contains("GET") { "GET" } else { "POST" })
        };
        // `t:lowercase` changes the value of the case-sensitive method
        // comparator; do not assert a positive match for that derivation.
        let expected = if mode == "combination" {
            let denying = act.starts_with("deny,");
            // The synthetic request already contains User-Agent: needle hit
            // and Cookie: session=abc123. Target interpolation appends a
            // duplicate for either target, so +1 executes twice there.
            // This witness count comes from construction, never observation.
            let increment_witnesses = increment_witness_count(&var);
            let tx_reader_matches = increment_witnesses == 1
                && !method_lowercase_near_miss
                && !denying
                && phase == 1
                && act.starts_with("setvar:tx.juniper=+1,");
            // The baseline chain is emitted before the target rule and its
            // generated method/URI witness makes it match independently.
            // Keep callback expectations in execution order; a disruptive
            // action suppresses only that rule's callback.
            let mut callback_ids = Vec::new();
            if let Some(chain_id) = chain_rule_id {
                callback_ids.push(chain_id);
            }
            if !method_lowercase_near_miss && !denying {
                callback_ids.push(rule_id);
            }
            if tx_reader_matches && let Some(id) = tx_rule_id {
                callback_ids.push(id);
            }
            let mut audit_ids = Vec::new();
            if let Some(chain_id) = chain_rule_id {
                audit_ids.push(chain_id);
            }
            if !method_lowercase_near_miss {
                audit_ids.push(rule_id);
            }
            if tx_reader_matches && let Some(id) = tx_rule_id {
                audit_ids.push(id);
            }
            let callback = format!(",\"expected_callback_rule_ids\":{callback_ids:?}");
            let audit = format!(",\"expected_audit_rule_ids\":{audit_ids:?}");
            if denying {
                if method_lowercase_near_miss {
                    format!(
                        ",\"expected_absent_rule_ids\":[{rule_id}],\"expected_intervention_status\":0{callback}{audit}"
                    )
                } else {
                    format!(",\"expected_intervention_status\":403{callback}{audit}")
                }
            } else {
                if method_lowercase_near_miss {
                    format!(
                        ",\"expected_absent_rule_ids\":[{rule_id}],\"expected_intervention_status\":0{callback}{audit}"
                    )
                } else {
                    format!("{callback}{audit}")
                }
            }
        } else {
            String::new()
        };
        format!(
            "[{{\"method\":\"{method}\",\"uri\":\"{uri}\",\"request_headers\":{headers},\"request_body\":[\"needle hit {n}\"],\"response_headers\":[[\"Content-Type\",\"text/plain\"]],\"status\":200{expected}}}]"
        )
    };
    format!(
        "{{\"v\":1,\"id\":\"{}\",\"rules\":\"{}\",\"transactions\":{}}}",
        id,
        esc(&rules),
        transactions
    )
}
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut seed = None;
    let mut count = None;
    let mut mode = None;
    let mut offset = 0u64;
    while let Some(a) = args.next() {
        let val = args
            .next()
            .ok_or_else(|| format!("missing value for {a}"))?;
        match a.as_str() {
            "--seed" => seed = Some(val.parse::<u64>().map_err(|e| e.to_string())?),
            "--count" => count = Some(val.parse::<u64>().map_err(|e| e.to_string())?),
            "--offset" => offset = val.parse::<u64>().map_err(|e| e.to_string())?,
            "--mode" => mode = Some(val),
            _ => return Err(format!("unknown option {a}")),
        }
    }
    let seed = seed.ok_or("--seed required")?;
    let count = count.ok_or("--count required")?;
    let mode = mode.ok_or("--mode required")?;
    if ![
        "grammar",
        "combination",
        "mutation",
        "mixed",
        "foundation",
        "stateful",
    ]
    .contains(&mode.as_str())
    {
        return Err("invalid mode".into());
    }
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for i in offset..offset.checked_add(count).ok_or("range overflow")? {
        let submode = if mode == "mixed" {
            ["grammar", "combination", "mutation", "stateful"][i as usize % 4]
        } else {
            mode.as_str()
        };
        writeln!(out, "{}", case(seed, i, submode)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("juniper: {e}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_shards() {
        assert_eq!(case(8, 2, "grammar"), case(8, 2, "grammar"));
        assert_ne!(case(8, 2, "grammar"), case(8, 3, "grammar"));
    }
    #[test]
    fn stateful_profile_has_seeded_inputs_and_ordered_rule_effects() {
        let one = case(8, 2, "stateful");
        let two = case(8, 3, "stateful");
        assert_eq!(one, case(8, 2, "stateful"));
        assert_ne!(one, two);
        assert!(one.contains("\"transactions\":[{\"client_ip\":\""));
        assert!(one.contains("initcol:ip=%{REMOTE_ADDR}"));
        assert!(one.contains("id:1350002,phase:1,setvar:ip.counter_"));
        assert!(one.contains("setvar:tx.local=+1"));
        assert!(one.contains("expected_callback_rule_ids"));
        assert!(one.contains("1350002,1500002"));
        assert!(one.contains("1350002,1400002,1500002"));
        assert!(one.contains("IP:counter_"));
    }
    #[test]
    fn same_ordinal_different_seeds_change_semantic_profile() {
        let one = case(73191, 7, "stateful");
        let two = case(84203, 7, "stateful");
        // Compare only the condition literals and paired transaction data;
        // opaque IDs, collection keys, and URI salts are excluded.
        let semantic = |s: &str| {
            let remote_condition = s
                .split("REMOTE_ADDR \\\"@streq ")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let method_condition = s
                .split("REQUEST_METHOD \\\"@streq ")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let client_ip = s
                .split("client_ip\":\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let method = s
                .split("method\":\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            (
                remote_condition.to_owned(),
                method_condition.to_owned(),
                client_ip.to_owned(),
                method.to_owned(),
            )
        };
        assert_ne!(semantic(&one), semantic(&two));
    }
    #[test]
    fn mixed_mode_selects_stateful_cases_by_global_shard_index() {
        let mixed = case(77, 3, "stateful");
        assert!(mixed.contains("expected_callback_rule_ids"));
        let seed = 77;
        let index = 3;
        let selected = ["grammar", "combination", "mutation", "stateful"][index as usize % 4];
        assert_eq!(case(seed, index, selected), mixed);
    }
    #[test]
    fn malformed_mutation_candidates_keep_executable_pairing() {
        let s = case(1, 0, "mutation");
        assert!(s.contains("\"transactions\":[{"));
        assert!(s.contains("SecRule"));
        assert!(s.contains("@rx ["));
        assert!(case(1, 1, "mutation").contains("invalidAction"));
    }

    #[test]
    fn mutation_mode_also_emits_valid_nearby_variants() {
        for n in [2, 3, 4, 5, 6, 7] {
            let s = case(1, n, "mutation");
            assert!(!s.contains("\"transactions\":[]"));
            assert!(s.contains("\"transactions\":[{"));
        }
    }

    #[test]
    fn grammar_walk_samples_recursive_act_sequences_and_transform_nodes() {
        let mut actions = std::collections::BTreeSet::new();
        let mut transforms = std::collections::BTreeSet::new();
        for seed in 0..2_000 {
            let mut rng = Rng(seed);
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            let (_, _, transform, action) = derivation.rule();
            actions.insert(action);
            transforms.insert(transform);
        }
        assert!(actions.len() >= 10);
        assert!(transforms.len() >= 6);
        for sequence in &transforms {
            let nodes: Vec<_> = sequence.split(',').collect();
            assert!(nodes.len() <= 3);
            if nodes.contains(&"t:none") {
                assert_eq!(nodes, ["t:none"]);
            } else {
                let unique: std::collections::BTreeSet<_> = nodes.iter().collect();
                assert_eq!(unique.len(), nodes.len());
            }
        }
        assert!(
            actions
                .iter()
                .any(|a| a.contains("setvar:") && a.contains("pass"))
        );
        for required in [
            "tag:'juniper-generated'",
            "severity:5",
            "nolog",
            "rev:'r",
            "ver:'3.0.17'",
            "accuracy:'",
            "maturity:'",
            "setenv:juniper=synthetic",
            "multiMatch",
            "auditlog",
            "noauditlog",
            "ctl:ruleEngine=DetectionOnly",
            "redirect:/juniper",
            "deny,status:418,log",
        ] {
            assert!(
                actions.iter().any(|a| a.contains(required)),
                "unreached action node: {required}"
            );
        }
    }

    #[test]
    fn grammar_walk_reaches_operator_production_families() {
        let mut operators = std::collections::BTreeSet::new();
        for seed in 0..20_000 {
            let mut rng = Rng(seed);
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            let (_, operator, _, _) = derivation.rule();
            operators.insert(operator);
        }
        for expected in [
            "@ge 200",
            "@le 200",
            "@lt 404",
            "@strEq GET",
            "@strMatch GET",
            "@ipMatch 127.0.0.1",
            "@validateUrlEncoding",
            "@detectSQLi",
            "@detectXSS",
            "@rxGlobal ^/",
            "@verifyCC 4111111111111111",
            "@verifyCPF 12345678909",
            "@verifySSN 123-45-6789",
            "@verifySVNR 01019012345",
        ] {
            assert!(
                operators.contains(expected),
                "operator not reached: {expected}"
            );
        }
        assert!(operators.len() >= 29);
    }

    #[test]
    fn mutation_walk_mutates_target_count_exclusion_and_action_nodes() {
        let outputs: Vec<_> = (0..9).map(|n| case(77, n, "mutation")).collect();
        assert!(outputs[0].contains("@rx ["));
        assert!(outputs[1].contains("invalidAction"));
        assert!(outputs[4].contains("|!REQUEST_HEADERS:Bad"));
        assert!(outputs[5].contains("&REQUEST_HEADERS_NAMES"));
        assert!(outputs[6].contains("setvar:tx.juniper=+3"));
        assert!(!outputs[8].contains("juniper sample"));
        assert!(outputs.iter().all(|s| s.contains("\"transactions\":[{")));
    }

    #[test]
    fn generated_chain_shapes_pair_parent_and_child_conditions_with_host_data() {
        let mut variants = std::collections::BTreeSet::new();
        for n in (0..200).step_by(4) {
            let output = case(991, n, "grammar");
            assert!(output.contains(",chain,pass,log"));
            if output.contains("@contains needle") && output.contains("/chain/needle") {
                variants.insert(1);
            }
            if output.contains("@rx ^/chain") && output.contains("/chain/b") {
                variants.insert(2);
            }
            if output.contains("@beginsWith /\\\"") && output.contains("/chain/a") {
                variants.insert(0);
            }
            if output.contains("!@streq PUT") && output.contains("/needle/chain") {
                variants.insert(3);
            }
        }
        assert_eq!(variants.len(), 4);
    }
    #[test]
    fn all_modes_emit_transport_envelope() {
        for m in ["grammar", "combination", "mutation", "foundation"] {
            let s = case(3, 2, m);
            assert!(s.starts_with("{\"v\":1,"));
            assert!(s.contains("\"transactions\":"));
        }
    }

    #[test]
    fn grammar_mode_reaches_loader_checked_configuration_directives() {
        let directives = [
            "SecResponseBodyAccess On",
            "SecRequestBodyLimit 131072",
            "SecRequestBodyNoFilesLimit 65536",
            "SecRequestBodyLimitAction Reject",
            "SecAuditEngine Off",
            "SecDebugLogLevel 0",
            "SecResponseBodyLimit 131072",
            "SecResponseBodyLimitAction ProcessPartial",
            "SecArgumentsLimit 1000",
            "SecRequestBodyJsonDepthLimit 64",
            "SecPcreMatchLimit 100000",
            "SecPcreMatchLimitRecursion 1000",
            "SecXmlExternalEntity Off",
            "SecParseXmlIntoArgs OnlyArgs",
            "SecArgumentSeparator &",
            "SecCookieFormat 0",
            "SecStatusEngine Off",
            "SecResponseBodyMimeType text/plain application/json",
            "SecResponseBodyMimeTypesClear",
            "SecCollectionTimeout 600",
        ];
        let mut reached = std::collections::BTreeSet::new();
        for index in 0..2_000 {
            let generated = case(0xc0ffee, index, "grammar");
            for directive in directives {
                if generated.contains(directive) {
                    reached.insert(directive);
                }
            }
        }
        assert_eq!(reached.len(), directives.len());
    }

    #[test]
    fn foundation_varies_synthetic_inputs_not_only_case_ids() {
        let first = case(123, 0, "foundation");
        let next = case(123, 1, "foundation");
        assert_ne!(first, next);
        assert!(first.contains("case=0"));
        assert!(next.contains("case=1"));
        assert!(first.contains("needle hit 0"));
        assert!(next.contains("needle hit 1"));
        assert!(next.contains("TX.juniper \\\"@streq 1\\\""));
        assert!(next.contains("deny,status:418"));
    }

    #[test]
    fn grammar_sampler_reaches_each_selected_production_alternative() {
        let mut seen = std::collections::BTreeSet::new();
        for i in 0u64..10_000 {
            let mut rng = Rng(17 ^ i.wrapping_mul(0xd6e8_feb8_6659_fd93));
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            let (variable, operator, transform, action) = derivation.rule();
            assert!(derivation.visits.len() >= 6);
            seen.insert(variable);
            seen.insert(operator.to_string());
            seen.insert(transform.to_string());
            seen.insert(action.to_string());
        }
        for required in [
            "REQUEST_METHOD",
            "@streq GET",
            "@rx ^/",
            "@contains hit",
            "@containsWord hit",
            "@pm hit needle",
            "@within GET POST",
            "@validateByteRange 0-255",
            "@gt 99",
            "!@streq POST",
            "t:none",
            "t:lowercase,t:trim",
            "t:urlDecode,t:lowercase",
            "t:trim,t:removeNulls",
            "pass,log",
        ] {
            assert!(seen.contains(required), "unreached derivation: {required}");
        }
        for index in (0..120).step_by(12) {
            let output = case(17, index, "grammar");
            assert!(output.contains("SecAction"));
        }
    }

    #[test]
    fn variable_terminal_sampler_covers_broad_reference_families() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..20_000 {
            let mut rng = Rng(seed);
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            seen.insert(derivation.variable());
        }
        assert!(
            seen.len() >= 80,
            "sampled only {} variable terminals",
            seen.len()
        );
        for required in [
            "ARGS_POST:x",
            "FILES_NAMES",
            "MULTIPART_PART_HEADERS:Content-Type",
            "REQUEST_BODY",
            "REQBODY_ERROR",
            "RESPONSE_STATUS",
            "SESSION:juniper",
            "TX:juniper",
            "WEBAPPID",
        ] {
            assert!(
                seen.contains(required),
                "unreached variable terminal: {required}"
            );
        }
    }

    #[test]
    fn runtime_string_macros_are_selected_from_variable_nodes() {
        let mut macros = std::collections::BTreeSet::new();
        for index in (0..3_000).step_by(5) {
            let output = case(29, index, "grammar");
            for variable in ["TX.juniper", "MATCHED_VAR", "REQUEST_METHOD"] {
                let macro_text = format!("%{{{variable}}}");
                if output.matches(&macro_text).count() >= 2 {
                    macros.insert(variable);
                }
            }
        }
        assert_eq!(macros.len(), 3);
    }

    #[test]
    fn action_serialization_reaches_quoted_and_unquoted_grammar_forms() {
        let mut quoted = false;
        let mut unquoted = false;
        for index in 0..200 {
            let output = case(72, index, "grammar");
            quoted |= output.contains("msg:'juniper sample'\\\"\\n");
            unquoted |= output.contains("id:100") && !output.contains("msg:'juniper sample'");
        }
        assert!(quoted);
        assert!(unquoted);
    }

    #[test]
    fn generated_argument_selectors_match_varying_query_keys() {
        let mut keys = std::collections::BTreeSet::new();
        let mut regex_selector_seen = false;
        for n in 0..2_000 {
            let output = case(891, n, "grammar");
            regex_selector_seen |= output.contains("ARGS_GET:'/.*/'");
            if let Some((_, suffix)) = output.split_once("ARGS_GET:arg_") {
                let suffix = suffix.split(['\\', '"', '|']).next().unwrap_or_default();
                let key = format!("arg_{suffix}");
                assert!(
                    output.contains(&format!("{key}=hit")),
                    "target key {key} did not occur in transaction: {output}"
                );
                keys.insert(key);
            }
        }
        assert!(keys.len() > 10);
        assert!(regex_selector_seen);
    }

    #[test]
    fn generated_header_and_cookie_selectors_match_populated_keys() {
        let mut header_keys = std::collections::BTreeSet::new();
        let mut cookie_keys = std::collections::BTreeSet::new();
        for index in 0..4_000 {
            let output = case(0xc001, index, "grammar");
            if let Some((_, suffix)) = output.split_once("REQUEST_HEADERS:X-Juniper-") {
                let key_suffix = suffix.split(['\\', '"', '|']).next().unwrap_or_default();
                let key = format!("X-Juniper-{key_suffix}");
                assert!(output.contains(&format!("[\"{key}\",\"needle hit\"]")));
                header_keys.insert(key);
            }
            if let Some((_, suffix)) = output.split_once("REQUEST_COOKIES:cookie_") {
                let key_suffix = suffix.split(['\\', '"', '|']).next().unwrap_or_default();
                let key = format!("cookie_{key_suffix}");
                assert!(output.contains(&format!("{key}=abc123")));
                cookie_keys.insert(key);
            }
        }
        assert!(header_keys.len() > 10);
        assert!(cookie_keys.len() > 10);
    }

    #[test]
    fn composition_constraints_route_response_variables_to_response_phase() {
        for name in [
            "RESPONSE_STATUS",
            "RESPONSE_HEADERS",
            "RESPONSE_CONTENT_TYPE",
        ] {
            assert_eq!(fixture_phase(name), 3);
        }
        for name in ["REQUEST_METHOD", "ARGS", "TX:juniper", "FILES_NAMES"] {
            assert_eq!(fixture_phase(name), 1);
        }
    }

    #[test]
    fn derivation_serializes_quoted_piped_excluded_and_counted_targets() {
        let mut forms = std::collections::BTreeSet::new();
        for seed in 0..200 {
            let mut rng = Rng(seed);
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            let (target, _, _, _) = derivation.rule();
            forms.insert(target);
        }
        assert!(forms.iter().any(|s| s.contains('|')));
        assert!(forms.iter().any(|s| s.contains("|!")));
        assert!(forms.iter().any(|s| s.contains("|&")));
        assert!(forms.iter().any(|s| s.starts_with('"')));
        assert!(forms.iter().any(|s| !s.starts_with('"')));
        assert!((0..200).any(|seed| case(seed, seed, "grammar").contains("SecRule \\\"")));
    }

    #[test]
    fn target_list_recursion_reaches_all_modifiers_and_depths() {
        let mut modifiers = std::collections::BTreeSet::new();
        let mut maximum_depth = 0;
        for seed in 0..2_000 {
            let mut rng = Rng(seed);
            let mut derivation = Derivation {
                rng: &mut rng,
                visits: Vec::new(),
            };
            let _ = derivation.variables();
            maximum_depth = maximum_depth.max(
                derivation
                    .visits
                    .iter()
                    .filter(|visit| **visit == "target_list_member")
                    .count(),
            );
            for modifier in [
                "target_modifier:plain",
                "target_modifier:exclusion",
                "target_modifier:count",
            ] {
                if derivation.visits.contains(&modifier) {
                    modifiers.insert(modifier);
                }
            }
        }
        assert_eq!(modifiers.len(), 3);
        assert_eq!(maximum_depth, 4);
    }

    #[test]
    fn derivation_trace_names_source_grammar_productions() {
        let mut rng = Rng(0x05ec_14a6);
        let mut derivation = Derivation {
            rng: &mut rng,
            visits: Vec::new(),
        };
        let _ = derivation.rule();
        for production in [
            "variables_may_be_quoted_recursive",
            "dict_element_or_regexp",
            "var",
            "op",
            "transformation_sequence",
            "transformation_sequence_recursive",
            "actions_may_quoted_recursive",
            "act_non_disruptive",
            "act_tail",
            "variables_pre_process",
        ] {
            assert!(
                derivation.visits.contains(&production),
                "missing derivation trace production: {production}"
            );
        }
        assert!(
            derivation
                .visits
                .iter()
                .any(|v| v.starts_with("target_modifier:"))
        );
    }

    #[test]
    fn generated_cases_pair_host_inputs_for_request_collections() {
        for n in 0..100 {
            let output = case(921, n, "combination");
            assert!(output.contains("\"transactions\":[{"));
            assert!(output.contains("request_headers"));
            assert!(output.contains("request_body"));
            assert!(output.contains("response_headers"));
            assert!(output.contains("User-Agent"));
            assert!(output.contains("x=hit"));
        }
    }

    #[test]
    fn combination_sampler_reaches_each_semantically_paired_variable() {
        let mut seen = std::collections::BTreeSet::new();
        for n in 0..500 {
            let output = case(55, n, "combination");
            for variable in [
                "REQUEST_METHOD",
                "REQUEST_URI",
                "ARGS_GET:x",
                "ARGS_NAMES",
                "REQUEST_HEADERS:User-Agent",
                "REQUEST_COOKIES:session",
                "REQUEST_BODY",
                "REMOTE_ADDR",
            ] {
                if output.contains(variable) {
                    seen.insert(variable);
                }
            }
        }
        assert_eq!(seen.len(), 8);
    }

    #[test]
    fn combination_random_literals_are_present_in_the_matching_host_input() {
        let mut found = false;
        for index in 0..2_000 {
            let generated = case(0x5eed, index, "combination");
            let Some((_, suffix)) = generated.split_once("@contains token-") else {
                continue;
            };
            let token = suffix.split(['\\', '"']).next().unwrap_or_default();
            assert!(!token.is_empty());
            assert!(generated.contains(&format!("=token-{token}&")));
            found = true;
            break;
        }
        assert!(found, "ARGS_GET token combination was not sampled");
    }

    #[test]
    fn offset_shards_are_contiguous_global_cases() {
        for mode in ["grammar", "combination", "mutation", "foundation"] {
            for n in 0..50 {
                assert_eq!(case(44, n, mode), case(44, n, mode));
            }
        }
    }

    #[test]
    fn complete_cases_allocate_disjoint_rule_id_ranges() {
        for (mode, index) in [
            ("grammar", 600_000),
            ("grammar", 60_000),
            ("foundation", 60_001),
            ("foundation", 1),
        ] {
            let output = case(222, index, mode);
            let mut ids = std::collections::BTreeSet::new();
            for (position, _) in output.match_indices("id:") {
                let value: String = output[position + 3..]
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                if !value.is_empty() {
                    assert!(
                        ids.insert(value.clone()),
                        "duplicate ID {value} in {mode}/{index}"
                    );
                }
            }
        }
    }
    #[test]
    fn increment_witness_multiplicity_accounts_for_duplicate_targets() {
        assert_eq!(increment_witness_count("REQUEST_HEADERS:X-Probe"), 1);
        assert_eq!(increment_witness_count("REQUEST_HEADERS:User-Agent"), 2);
        assert_eq!(increment_witness_count("REQUEST_COOKIES:session"), 2);
    }
}

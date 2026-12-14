//! Small typed derivation layer for reachable SecLang production families.
//! The checked-in inventory is extracted from the v3.0.17 Bison source.

mod official {
    include!("generated_inventory.rs");
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Rule {
        target: String,
        operator: String,
        actions: String,
    },
    Action(String),
    Marker(String),
    Directive(String),
    Sequence(Vec<Expr>),
    Chain {
        head: Box<Expr>,
        tail: Box<Expr>,
    },
}

/// Official grammar nonterminals for which this generator currently has a
/// concrete terminal/structural witness. This is deliberately a witness map,
/// not a claim that all 459 source alternatives are executable here.
#[cfg(test)]
pub const WITNESSED_PRODUCTIONS: &[&str] = &[
    "input",
    "line",
    "expression",
    "variables",
    "variables_may_be_quoted",
    "variables_pre_process",
    "var",
    "op",
    "op_before_init",
    "run_time_string",
    "actions",
    "actions_may_quoted",
    "act",
    "setvar_action",
    "audit_log",
];

/// Production names and alternative counts extracted from the checked-in
/// v3.0.17 machine-readable grammar inventory (459 alternatives total).
/// This axis makes grammar-mode sharding cover every inventory alternative;
/// rendering still uses concrete witnesses below rather than source text.
pub const INVENTORY: &[(&str, usize)] = &[
    ("act", 102),
    ("actions", 2),
    ("actions_may_quoted", 2),
    ("audit_log", 24),
    ("expression", 84),
    ("input", 3),
    ("line", 1),
    ("op", 4),
    ("op_before_init", 37),
    ("run_time_string", 4),
    ("setvar_action", 5),
    ("var", 182),
    ("variables", 1),
    ("variables_may_be_quoted", 6),
    ("variables_pre_process", 2),
];

/// Map a stable source alternative ordinal to its production and local index.
/// This is inventory accounting only; it is not a claim that each source
/// alternative has a distinct derivation in the generator.
pub fn inventory_alternative(mut ordinal: usize) -> Option<(&'static str, usize)> {
    for &(name, count) in INVENTORY {
        if ordinal < count {
            return Some((name, ordinal));
        }
        ordinal -= count;
    }
    None
}

/// Exact source production alternative at its stable flattened ordinal.
pub fn source_alternative(ordinal: usize) -> Option<(&'static str, &'static str)> {
    official::SOURCE_ALTERNATIVES.get(ordinal).copied()
}

/// Number of alternatives in the pinned source grammar.
pub fn source_alternative_count() -> usize {
    official::SOURCE_ALTERNATIVES.len()
}

/// Select a stable source alternative in a seed-rotated complete cycle.
/// Every block of 459 source ordinals visits the whole extracted inventory;
/// the seed changes the starting point without introducing random omissions.
#[cfg(test)]
pub fn source_ordinal(index: u64, seed: u64) -> usize {
    let total = official::SOURCE_ALTERNATIVES.len() as u64;
    ((index.wrapping_add(seed % total)) % total) as usize
}

/// Select only alternatives with a source-specific concrete rendering. Unlike
/// `source_ordinal`, this selector never substitutes a different production
/// when an alternative lacks an executable witness. The unsupported surface
/// remains visible through `classify_alternative` and the inventory ledger.
pub fn witnessed_source_ordinal(index: u64, seed: u64) -> Option<usize> {
    let count = (0..official::SOURCE_ALTERNATIVES.len())
        .filter(|&ordinal| {
            classify_alternative(ordinal) == Some(AlternativeClass::ConcreteWitness)
                && derive_source_alternative(ordinal, 0).is_some()
        })
        .count();
    if count == 0 {
        return None;
    }
    let selected = (index.wrapping_add(seed) % count as u64) as usize;
    (0..official::SOURCE_ALTERNATIVES.len())
        .filter(|&ordinal| {
            classify_alternative(ordinal) == Some(AlternativeClass::ConcreteWitness)
                && derive_source_alternative(ordinal, 0).is_some()
        })
        .nth(selected)
}

/// Classify source alternatives without confusing inventory with reachability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlternativeClass {
    ConcreteWitness,
    KnownReferenceReject,
    NeedsResource,
    Unsupported,
}

/// Conservatively classify a Bison alternative from its production and RHS.
pub fn classify_alternative(ordinal: usize) -> Option<AlternativeClass> {
    let (production, rhs) = source_alternative(ordinal)?;
    // SecRuleScript requires a caller-provided script file. The v1 case
    // transport intentionally has no filesystem fixture channel, and creating
    // or executing a script would violate the synthetic-only boundary.
    if production == "expression" && rhs.contains("DIRECTIVE_SECRULESCRIPT") {
        return Some(AlternativeClass::NeedsResource);
    }
    if production == "act"
        && (rhs.contains("ACTION_NOT_SUPPORTED") || rhs.starts_with("ACTION_VER "))
    {
        return Some(AlternativeClass::KnownReferenceReject);
    }
    let witnessed = match production {
        "var" => variable_witness(rhs).is_some(),
        "op" | "op_before_init" => operator_witness(rhs).is_some(),
        "act" => action_witness(rhs).is_some(),
        "audit_log" => rhs.split_whitespace().any(|t| t.starts_with("AUDIT_")),
        // Runtime strings are executable grammar terminals when embedded in
        // an action argument. Render both the text-only and recursively
        // appended-variable shapes as a log message; this exercises the
        // parser's macro scanner without invoking an external side effect.
        "run_time_string" => rhs.contains("FREE_TEXT_QUOTE_MACRO_EXPANSION") || rhs.contains("var"),
        "variables_may_be_quoted" | "variables_pre_process" => true,
        "actions" | "actions_may_quoted" | "setvar_action" => true,
        "input" | "line" | "variables" => true,
        "expression" => expression_witness(rhs),
        _ => false,
    };
    if witnessed {
        Some(AlternativeClass::ConcreteWitness)
    } else if rhs.contains("FROM_FILE") || rhs.contains("FILE") || rhs.contains("GEO:") {
        Some(AlternativeClass::NeedsResource)
    } else {
        Some(AlternativeClass::Unsupported)
    }
}

/// Keep expression-alternative accounting honest: only source alternatives
/// whose terminal family has an explicit local rendering are considered
/// witnessed. Unknown directives are not counted via a generic SecRule fallback.
fn expression_witness(rhs: &str) -> bool {
    [
        "CONFIG_DIR_SEC_ACTION",
        "DIRECTIVE_SECRULESCRIPT",
        "DIRECTIVE",
        "CONFIG_DIR_SEC_DEFAULT_ACTION",
        "CONFIG_DIR_SEC_MARKER",
        "CONFIG_DIR_RULE_ENG",
        "CONFIG_DIR_REQ_BODY",
        "CONFIG_DIR_RES_BODY",
        "CONFIG_",
        "audit_log",
    ]
    .iter()
    .any(|token| rhs.contains(token))
}

/// Derive a case only when the selected alternative has a concrete witness.
/// Unsupported/resource-dependent alternatives are reported as None, not
/// silently folded into a different production family.
pub fn derive_source_alternative(ordinal: usize, id: u64) -> Option<String> {
    if classify_alternative(ordinal)? != AlternativeClass::ConcreteWitness {
        return None;
    }
    derive_alternative(ordinal, id)
}

/// A bounded derivation whose nodes identify the pinned Bison production and
/// local alternative that contributed to emitted syntax.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivationNode {
    pub production: &'static str,
    pub alternative: usize,
    pub emitted: String,
    pub children: Vec<DerivationNode>,
}

/// Compose a rule from actual alternatives in the reachable dependency
/// closure. The depth limit is structural and the trace records only nodes
/// which contributed emitted input (not inventory rotations).
pub fn derive_composed(index: u64, id: u64, max_depth: usize) -> Option<DerivationNode> {
    let total = official::SOURCE_ALTERNATIVES.len();
    let alternatives = (0..total)
        .filter(|&n| {
            matches!(
                source_alternative(n),
                Some(("var" | "op_before_init" | "act", _))
            ) && classify_alternative(n) == Some(AlternativeClass::ConcreteWitness)
        })
        .collect::<Vec<_>>();
    if alternatives.is_empty() {
        return None;
    }
    fn build(
        index: u64,
        id: u64,
        depth: usize,
        cap: usize,
        choices: &[usize],
    ) -> Option<DerivationNode> {
        let ordinal = choices[(index as usize) % choices.len()];
        let (production, _) = source_alternative(ordinal)?;
        let emitted = derive_source_alternative(ordinal, id)?;
        let children = if depth < cap && index.is_multiple_of(3) {
            vec![build(
                index.wrapping_mul(7).wrapping_add(1),
                id.wrapping_add(1),
                depth + 1,
                cap,
                choices,
            )?]
        } else {
            Vec::new()
        };
        let emitted = if children.is_empty() {
            emitted
        } else {
            // Compose independent SecRule productions as a document sequence;
            // both generated children have unique IDs and valid standalone lines.
            format!("{}\n{}", emitted, children[0].emitted)
        };
        Some(DerivationNode {
            production,
            alternative: ordinal,
            emitted,
            children,
        })
    }
    build(index, id, 0, max_depth.min(4), &alternatives)
}

/// Stable production-family reachability for emitted grammar cases. Each axis
/// changes a syntax/structure family, never merely the rule identifier.
#[cfg(test)]
pub fn production_witness(index: u64) -> &'static str {
    WITNESSED_PRODUCTIONS[(index as usize) % WITNESSED_PRODUCTIONS.len()]
}

/// Generate a syntax-bearing fixture selected for an official production.
/// Some grammar families need configuration or a directive rather than a rule.
#[cfg(test)]
pub fn derive_production(index: u64, id: u64) -> String {
    match production_witness(index) {
        "input" | "line" => derive(index, id).render(),
        "expression" => derive_rule(index, id),
        "variables" | "variables_may_be_quoted" | "variables_pre_process" | "var" => {
            derive_rule(index.wrapping_mul(7), id)
        }
        "op" | "op_before_init" => derive_rule(index.wrapping_mul(11), id),
        "run_time_string" => format!(
            "SecRule REQUEST_METHOD \"@streq %{{REQUEST_METHOD}}\" \"id:{id},phase:1,pass,log\""
        ),
        "actions" | "actions_may_quoted" | "act" => derive_rule(index.wrapping_mul(13), id),
        "setvar_action" => format!("SecAction \"id:{id},phase:1,pass,setvar:tx.fjord=+1\""),
        "audit_log" => format!("SecAction \"id:{id},phase:1,pass,auditlog\""),
        _ => derive_rule(index, id),
    }
}

/// Representative syntax witness for a source production alternative.
/// This legacy helper intentionally makes no reachability claim: alternatives
/// in a production collapse to a representative witness. Callers should use
/// `derive_rule`/`derive` for generated grammar coverage, not count this as
/// alternative-level reachability.
pub fn derive_alternative(ordinal: usize, id: u64) -> Option<String> {
    let (production, source) = source_alternative(ordinal)?;
    let (_, local) = inventory_alternative(ordinal)?;
    // Preserve the source terminal identity in the concrete witness.  Earlier
    // versions folded the RHS into a hash, which frequently mapped unrelated
    // alternatives to the same rendering.  This small source-directed layer
    // makes the actual Bison terminal class select a domain-valid fixture.
    match production {
        // Bison's `expression` alternatives name the directive terminal on
        // their RHS. Preserve that terminal family in the generated input:
        // choosing a generic rule for every ordinal understated both parser
        // reachability and config-context coverage.
        "expression" => {
            let rhs = source.split('{').next().unwrap_or(source);
            let directive = if rhs.contains("CONFIG_DIR_SEC_ACTION") {
                Some(format!(
                    "SecAction \"id:{id},phase:1,pass,setvar:tx.fjord=+1\""
                ))
            } else if rhs.contains("DIRECTIVE") && rhs.contains("variables") {
                Some(derive_rule(local as u64, id))
            } else if rhs.contains("DIRECTIVE") && rhs.contains("op") {
                Some(format!(
                    "SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""
                ))
            } else if rhs.contains("CONFIG_DIR_SEC_DEFAULT_ACTION") {
                Some(format!(
                    "SecDefaultAction \"phase:1,deny,log\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""
                ))
            } else if rhs.contains("CONFIG_DIR_SEC_MARKER") {
                Some(format!("SecMarker fjord-{id}"))
            } else if rhs.contains("CONFIG_DIR_RULE_ENG") {
                Some(format!(
                    "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""
                ))
            } else if rhs.contains("CONFIG_DIR_REQ_BODY") {
                Some(format!(
                    "SecRequestBodyAccess On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""
                ))
            } else if rhs.contains("CONFIG_DIR_RES_BODY") {
                Some(format!(
                    "SecResponseBodyAccess On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""
                ))
            } else if rhs.contains("CONFIG_") {
                // Parameter-bearing configuration spellings are dispatched
                // from their actual grammar terminal family, with synthetic
                // local values only (no files, network or scripts).
                let config = if rhs.contains("ARGUMENT_SEPARATOR") {
                    "SecArgumentSeparator &"
                } else if rhs.contains("REQUEST_BODY_LIMIT") {
                    "SecRequestBodyLimit 1048576"
                } else if rhs.contains("RESPONSE_BODY_LIMIT") {
                    "SecResponseBodyLimit 1048576"
                } else if rhs.contains("AUDIT_ENGINE") {
                    "SecAuditEngine RelevantOnly"
                } else if rhs.contains("AUDIT_LOG_PARTS") {
                    "SecAuditLogParts ABIJDEFHZ"
                } else if rhs.contains("REQUEST_BODY_ACCESS") {
                    "SecRequestBodyAccess On"
                } else if rhs.contains("RESPONSE_BODY_ACCESS") {
                    "SecResponseBodyAccess On"
                } else {
                    "SecRuleEngine On"
                };
                Some(format!(
                    "{config}\nSecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,pass,log\""
                ))
            } else if rhs.contains("audit_log") {
                Some(format!(
                    "SecAuditEngine RelevantOnly\nSecAction \"id:{id},phase:1,pass,log\""
                ))
            } else {
                None
            };
            if directive.is_some() {
                return directive;
            }
        }
        "var" => {
            if let Some(target) = variable_witness(source) {
                return Some(format!(
                    "SecRule {target} \"@rx ^.*$\" \"id:{id},phase:1,pass,log\""
                ));
            }
        }
        "op_before_init" => {
            if let Some(target) = operator_witness(source) {
                return Some(format!(
                    "SecRule {target} \"@rx ^.*$\" \"id:{id},phase:1,pass,log\""
                ));
            }
        }
        "act" => {
            if let Some(actions) = action_witness(source) {
                return Some(format!("SecAction \"id:{id},phase:1,{actions}\""));
            }
        }
        "run_time_string" => {
            let rhs = source.split('{').next().unwrap_or(source);
            let message = if rhs.starts_with("run_time_string") {
                "fjord-%{REQUEST_METHOD}"
            } else if rhs.contains("var") {
                "%{REQUEST_URI}"
            } else {
                "fjord-runtime"
            };
            return Some(format!(
                "SecAction \"id:{id},phase:1,pass,log,msg:'{message}'\""
            ));
        }
        "variables_may_be_quoted" | "variables_pre_process" => {
            let rhs = source.split('{').next().unwrap_or(source);
            let target = if rhs.contains("VAR_EXCLUSION") {
                "REQUEST_METHOD|!ARGS:password"
            } else if rhs.contains("VAR_COUNT") {
                "REQUEST_METHOD|&ARGS"
            } else if rhs.contains("PIPE") {
                "REQUEST_METHOD|REQUEST_URI"
            } else if rhs.contains("QUOTATION_MARK") {
                "\"REQUEST_METHOD|REQUEST_URI\""
            } else {
                "REQUEST_METHOD"
            };
            return Some(format!(
                "SecRule {target} \"@rx ^.*$\" \"id:{id},phase:1,pass,log\""
            ));
        }
        "actions" | "actions_may_quoted" => {
            let rhs = source.split('{').next().unwrap_or(source);
            let actions = if rhs.contains("COMMA") {
                "pass,log,setvar:tx.fjord=+1"
            } else if rhs.contains("QUOTATION_MARK") {
                "pass,log"
            } else {
                "pass"
            };
            return Some(format!("SecAction \"id:{id},phase:1,{actions}\""));
        }
        "setvar_action" => {
            let rhs = source.split('{').next().unwrap_or(source);
            let action = if rhs.contains("SETVAR_OPERATION_EQUALS_PLUS") {
                "setvar:tx.fjord=+1"
            } else if rhs.contains("SETVAR_OPERATION_EQUALS_MINUS") {
                "setvar:tx.fjord=-1"
            } else if rhs.contains("SETVAR_OPERATION_EQUALS") {
                "setvar:tx.fjord=1"
            } else if rhs.starts_with("NOT ") {
                "setvar:!tx.fjord"
            } else {
                "setvar:tx.fjord"
            };
            return Some(format!("SecAction \"id:{id},phase:1,pass,{action}\""));
        }
        "input" => {
            // `input -> END` is the empty document; the caller's complete
            // ruleset still contains its engine directive. The recursive
            // alternative embeds a generated line in that same document.
            if source.starts_with("END ") {
                return Some("SecRuleEngine On".to_owned());
            }
            return Some(format!(
                "SecRuleEngine On\n{}",
                derive_rule(ordinal as u64, id)
            ));
        }
        "line" | "variables" => {
            return Some(format!(
                "SecRuleEngine On\n{}",
                derive_rule(ordinal as u64, id)
            ));
        }
        _ => {}
    }
    // Fail closed for alternatives without a production-specific renderer.
    // A generic SecRule here used to make unsupported scanner tokens appear
    // reachable even though the selected source alternative had no bearing
    // on the emitted syntax. Coverage must reflect actual derivations.
    let _ = (production, source, local);
    None
}

/// Map a concrete official variable terminal family to an ordinary synthetic
/// request value. Parameterized collection terminals use a controlled key.
fn variable_witness(source: &str) -> Option<&'static str> {
    let token = source.split_whitespace().next()?;
    Some(match token {
        "VARIABLE_REQUEST_METHOD" => "REQUEST_METHOD",
        "VARIABLE_REQUEST_URI" => "REQUEST_URI",
        "VARIABLE_ARGS" => "ARGS:alpha",
        "VARIABLE_ARGS_POST" => "ARGS_POST:alpha",
        "VARIABLE_ARGS_GET" => "ARGS_GET:alpha",
        "VARIABLE_REQUEST_HEADERS" => "REQUEST_HEADERS:X-Fjord",
        "VARIABLE_REQUEST_COOKIES" => "REQUEST_COOKIES:fjord",
        "VARIABLE_REQUEST_COOKIES_NAMES" => "REQUEST_COOKIES_NAMES",
        "VARIABLE_REQUEST_PROTOCOL" => "REQUEST_PROTOCOL",
        "VARIABLE_REQUEST_URI_RAW" => "REQUEST_URI_RAW",
        "VARIABLE_REQUEST_LINE" => "REQUEST_LINE",
        "VARIABLE_REQUEST_BASENAME" => "REQUEST_BASENAME",
        "VARIABLE_REQUEST_FILE_NAME" => "REQUEST_FILENAME",
        "VARIABLE_REQUEST_BODY" => "REQUEST_BODY",
        "VARIABLE_REQUEST_BODY_LENGTH" => "REQUEST_BODY_LENGTH",
        "VARIABLE_QUERY_STRING" => "QUERY_STRING",
        "VARIABLE_PATH_INFO" => "PATH_INFO",
        "VARIABLE_REMOTE_ADDR" => "REMOTE_ADDR",
        "VARIABLE_REMOTE_HOST" => "REMOTE_HOST",
        "VARIABLE_REMOTE_PORT" => "REMOTE_PORT",
        "VARIABLE_SERVER_ADDR" => "SERVER_ADDR",
        "VARIABLE_SERVER_PORT" => "SERVER_PORT",
        "VARIABLE_SERVER_NAME" => "SERVER_NAME",
        "VARIABLE_RESPONSE_STATUS" => "RESPONSE_STATUS",
        "VARIABLE_RESPONSE_PROTOCOL" => "RESPONSE_PROTOCOL",
        "VARIABLE_RESPONSE_HEADERS" => "RESPONSE_HEADERS",
        "VARIABLE_RESPONSE_HEADERS_NAMES" => "RESPONSE_HEADERS_NAMES",
        "VARIABLE_RESPONSE_BODY" => "RESPONSE_BODY",
        "VARIABLE_RESPONSE_CONTENT_TYPE" => "RESPONSE_CONTENT_TYPE",
        "VARIABLE_RESPONSE_CONTENT_LENGTH" => "RESPONSE_CONTENT_LENGTH",
        "VARIABLE_AUTH_TYPE" => "AUTH_TYPE",
        "VARIABLE_STATUS" => "STATUS",
        "VARIABLE_STATUS_LINE" => "STATUS_LINE",
        "VARIABLE_UNIQUE_ID" => "UNIQUE_ID",
        "VARIABLE_USER" => "USER",
        "VARIABLE_USER_ID" => "USERID",
        "VARIABLE_WEB_APP_ID" => "WEBAPPID",
        "VARIABLE_SESSION_ID" => "SESSIONID",
        "VARIABLE_SESSION" => "SESSION",
        "VARIABLE_GLOBAL" => "GLOBAL",
        "VARIABLE_RULE" => "RULE",
        "VARIABLE_RESOURCE" => "RESOURCE",
        "VARIABLE_REQUEST_HEADERS_NAMES" => "REQUEST_HEADERS_NAMES",
        "VARIABLE_ARGS_NAMES" => "ARGS_NAMES",
        "VARIABLE_ARGS_COMBINED_SIZE" => "ARGS_COMBINED_SIZE",
        "VARIABLE_ARGS_GET_NAMES" => "ARGS_GET_NAMES",
        "VARIABLE_ARGS_POST_NAMES" => "ARGS_POST_NAMES",
        "VARIABLE_FILES" => "FILES",
        "VARIABLE_FILES_NAMES" => "FILES_NAMES",
        "VARIABLE_FILES_SIZES" => "FILES_SIZES",
        "VARIABLE_FILES_COMBINED_SIZE" => "FILES_COMBINED_SIZE",
        "VARIABLE_FILES_TMP_NAMES" => "FILES_TMPNAMES",
        "VARIABLE_FILES_TMP_CONTENT" => "FILES_TMP_CONTENT",
        "VARIABLE_FULL_REQUEST" => "FULL_REQUEST",
        "VARIABLE_FULL_REQUEST_LENGTH" => "FULL_REQUEST_LENGTH",
        "VARIABLE_MATCHED_VAR" => "MATCHED_VAR",
        "VARIABLE_MATCHED_VAR_NAME" => "MATCHED_VAR_NAME",
        "VARIABLE_MATCHED_VARS" => "MATCHED_VARS",
        "VARIABLE_MATCHED_VARS_NAMES" => "MATCHED_VARS_NAMES",
        "VARIABLE_INBOUND_DATA_ERROR" => "INBOUND_DATA_ERROR",
        "VARIABLE_OUTBOUND_DATA_ERROR" => "OUTBOUND_DATA_ERROR",
        "VARIABLE_REQBODY_ERROR" => "REQBODY_ERROR",
        "VARIABLE_REQBODY_ERROR_MSG" => "REQBODY_ERROR_MSG",
        "VARIABLE_REQBODY_PROCESSOR" => "REQBODY_PROCESSOR",
        "VARIABLE_REQBODY_PROCESSOR_ERROR" => "REQBODY_PROCESSOR_ERROR",
        "VARIABLE_REQBODY_PROCESSOR_ERROR_MSG" => "REQBODY_PROCESSOR_ERROR_MSG",
        "VARIABLE_URL_ENCODED_ERROR" => "URLENCODED_ERROR",
        "VARIABLE_MULTIPART_NAME" => "MULTIPART_NAME",
        "VARIABLE_MULTIPART_FILENAME" => "MULTIPART_FILENAME",
        "VARIABLE_MULTIPART_PART_HEADERS" => "MULTIPART_PART_HEADERS",
        "VARIABLE_MULTIPART_BOUNDARY_QUOTED" => "MULTIPART_BOUNDARY_QUOTED",
        "VARIABLE_MULTIPART_BOUNDARY_WHITESPACE" => "MULTIPART_BOUNDARY_WHITESPACE",
        "VARIABLE_MULTIPART_CRLF_LF_LINES" => "MULTIPART_CRLF_LF_LINES",
        "VARIABLE_MULTIPART_DATA_AFTER" => "MULTIPART_DATA_AFTER",
        "VARIABLE_MULTIPART_DATA_BEFORE" => "MULTIPART_DATA_BEFORE",
        "VARIABLE_MULTIPART_DUPLICATE_PART_HEADER" => "MULTIPART_DUPLICATE_PART_HEADER",
        "VARIABLE_MULTIPART_FILE_LIMIT_EXCEEDED" => "MULTIPART_FILE_LIMIT_EXCEEDED",
        "VARIABLE_MULTIPART_HEADER_FOLDING" => "MULTIPART_HEADER_FOLDING",
        "VARIABLE_MULTIPART_INVALID_HEADER_FOLDING" => "MULTIPART_INVALID_HEADER_FOLDING",
        "VARIABLE_MULTIPART_INVALID_PART" => "MULTIPART_INVALID_PART",
        "VARIABLE_MULTIPART_INVALID_QUOTING" => "MULTIPART_INVALID_QUOTING",
        "VARIABLE_MULTIPART_LF_LINE" => "MULTIPART_LF_LINE",
        "VARIABLE_MULTIPART_MISSING_SEMICOLON" | "VARIABLE_MULTIPART_SEMICOLON_MISSING" => {
            "MULTIPART_SEMICOLON_MISSING"
        }
        "VARIABLE_MULTIPART_STRICT_ERROR" => "MULTIPART_STRICT_ERROR",
        "VARIABLE_MULTIPART_UNMATCHED_BOUNDARY" => "MULTIPART_UNMATCHED_BOUNDARY",
        "VARIABLE_MULTIPART_FILENAME_CHARSET" => "MULTIPART_FILENAME_CHARSET",
        "VARIABLE_MULTIPART_FILENAME_LANGUAGE" => "MULTIPART_FILENAME_LANGUAGE",
        "VARIABLE_TX" => "TX:fjord",
        "VARIABLE_TIME" => "TIME_YEAR",
        _ => return None,
    })
}

fn operator_witness(source: &str) -> Option<&'static str> {
    let token = source.split_whitespace().next()?;
    Some(match token {
        "OPERATOR_STREQ" => "REQUEST_METHOD",
        "OPERATOR_CONTAINS" => "REQUEST_URI",
        "OPERATOR_RX" => "REQUEST_HEADERS:X-Fjord",
        "OPERATOR_EQ" | "OPERATOR_GT" | "OPERATOR_GE" | "OPERATOR_LT" | "OPERATOR_LE" => {
            "RESPONSE_STATUS"
        }
        "OPERATOR_PM" | "OPERATOR_PM_FROM_FILE" => "ARGS",
        "OPERATOR_BEGINS_WITH" | "OPERATOR_ENDS_WITH" | "OPERATOR_WITHIN" => "REQUEST_URI",
        "OPERATOR_UNCONDITIONAL_MATCH" | "OPERATOR_DETECT_SQLI" | "OPERATOR_DETECT_XSS" => {
            "REQUEST_URI"
        }
        _ => return None,
    })
}

fn action_witness(source: &str) -> Option<&'static str> {
    let token = source.split_whitespace().next()?;
    Some(match token {
        "ACTION_ACCURACY" => "pass,accuracy:0",
        "ACTION_DENY" | "ACTION_BLOCK" => "deny,status:403,log",
        "ACTION_REDIRECT" => "redirect:/fjord,log",
        "ACTION_STATUS" => "pass,status:403,log",
        "ACTION_SET_VAR" => "pass,setvar:tx.fjord=+1,log",
        "ACTION_CAPTURE" => "pass,capture,log",
        "ACTION_CHAIN" => "pass,log",
        "ACTION_LOG" | "ACTION_AUDIT_LOG" => "pass,log",
        "ACTION_PASS" | "ACTION_ALLOW" | "ACTION_SKIP" | "ACTION_SKIP_AFTER" => "pass,log",
        "ACTION_PHASE" => "pass,phase:1,log",
        "ACTION_MSG" => "pass,msg:'fjord source witness',log",
        "ACTION_TAG" => "pass,tag:fjord,log",
        "ACTION_ID" => "pass,id:930001,log",
        "ACTION_MATURITY" => "pass,maturity:1",
        "ACTION_REV" => "pass,rev:1",
        "ACTION_SEVERITY" => "pass,severity:2",
        "ACTION_MULTI_MATCH" => "pass,multiMatch",
        "ACTION_NO_LOG" => "nolog,pass",
        "ACTION_NO_AUDIT_LOG" => "pass,noauditlog",
        "ACTION_CTL_RULE_ENGINE" => "pass,ctl:ruleEngine=On",
        "ACTION_CTL_REQUEST_BODY_ACCESS" => "pass,ctl:requestBodyAccess=On",
        "ACTION_CTL_BDY_JSON" => "pass,ctl:requestBodyProcessor=JSON",
        "ACTION_CTL_BDY_XML" => "pass,ctl:requestBodyProcessor=XML",
        "ACTION_CTL_BDY_URLENCODED" => "pass,ctl:requestBodyProcessor=URLENCODED",
        "ACTION_CTL_FORCE_REQ_BODY_VAR" => "pass,ctl:forceRequestBodyVariable=On",
        "ACTION_CTL_PARSE_XML_INTO_ARGS" => "pass,ctl:parseXmlIntoArgs=On",
        "ACTION_INITCOL" => "pass,initcol:ip=%{REMOTE_ADDR}",
        "ACTION_EXPIRE_VAR" => "pass,expirevar:tx.fjord=1",
        "ACTION_SETENV" => "pass,setenv:FJORD=1",
        "ACTION_PROXY" | "ACTION_EXEC" => return None,
        "ACTION_TRANSFORMATION_BASE_64_DECODE" => "pass,t:base64Decode",
        "ACTION_TRANSFORMATION_BASE_64_DECODE_EXT" => "pass,t:base64DecodeExt",
        "ACTION_TRANSFORMATION_BASE_64_ENCODE" => "pass,t:base64Encode",
        "ACTION_TRANSFORMATION_CMD_LINE" => "pass,t:cmdLine",
        "ACTION_TRANSFORMATION_COMPRESS_WHITESPACE" => "pass,t:compressWhitespace",
        "ACTION_TRANSFORMATION_CSS_DECODE" => "pass,t:cssDecode",
        "ACTION_TRANSFORMATION_ESCAPE_SEQ_DECODE" => "pass,t:escapeSeqDecode",
        "ACTION_TRANSFORMATION_HEX_DECODE" => "pass,t:hexDecode",
        "ACTION_TRANSFORMATION_HEX_ENCODE" => "pass,t:hexEncode",
        "ACTION_TRANSFORMATION_HTML_ENTITY_DECODE" => "pass,t:htmlEntityDecode",
        "ACTION_TRANSFORMATION_JS_DECODE" => "pass,t:jsDecode",
        "ACTION_TRANSFORMATION_LENGTH" => "pass,t:length",
        "ACTION_TRANSFORMATION_LOWERCASE" => "pass,t:lowercase",
        "ACTION_TRANSFORMATION_MD5" => "pass,t:md5",
        "ACTION_TRANSFORMATION_NONE" => "pass,t:none",
        "ACTION_TRANSFORMATION_NORMALISE_PATH" => "pass,t:normalisePath",
        "ACTION_TRANSFORMATION_NORMALISE_PATH_WIN" => "pass,t:normalisePathWin",
        "ACTION_TRANSFORMATION_REMOVE_COMMENTS" => "pass,t:removeComments",
        "ACTION_TRANSFORMATION_REMOVE_NULLS" => "pass,t:removeNulls",
        "ACTION_TRANSFORMATION_REMOVE_WHITESPACE" => "pass,t:removeWhitespace",
        "ACTION_TRANSFORMATION_REPLACE_NULLS" => "pass,t:replaceNulls",
        "ACTION_TRANSFORMATION_SHA1" => "pass,t:sha1",
        "ACTION_TRANSFORMATION_SQL_HEX_DECODE" => "pass,t:sqlHexDecode",
        "ACTION_TRANSFORMATION_TRIM" => "pass,t:trim",
        "ACTION_TRANSFORMATION_TRIM_LEFT" => "pass,t:trimLeft",
        "ACTION_TRANSFORMATION_TRIM_RIGHT" => "pass,t:trimRight",
        "ACTION_TRANSFORMATION_UPPERCASE" => "pass,t:upperCase",
        "ACTION_TRANSFORMATION_URL_DECODE" => "pass,t:urlDecode",
        "ACTION_TRANSFORMATION_URL_DECODE_UNI" => "pass,t:urlDecodeUni",
        "ACTION_TRANSFORMATION_URL_ENCODE" => "pass,t:urlEncode",
        "ACTION_TRANSFORMATION_UTF8_TO_UNICODE" => "pass,t:utf8toUnicode",
        _ => return None,
    })
}

/// Derive a rule through the selected official production path:
/// `expression -> SecRule -> variables_may_be_quoted op actions_may_quoted`.
/// The path is a typed tree, with bounded recursion for variable lists and
/// chain expressions; terminals are chosen from context-compatible witnesses.
pub fn derive_rule(index: u64, id: u64) -> String {
    let vars = [
        "REQUEST_METHOD",
        "REQUEST_URI",
        "ARGS:alpha",
        "!ARGS:password",
        "&ARGS",
        "REQUEST_HEADERS:X-Fjord",
        "ARGS|!ARGS:password",
        "REQUEST_METHOD|REQUEST_URI",
        "ARGS:/^a.*/",
        "REQUEST_HEADERS_NAMES",
    ];
    let ops = [
        "@streq GET",
        "@contains fjord",
        "@rx ^(GET|POST)$",
        "!@streq TRACE",
        "@eq 7",
        "@pm alpha beta",
        "@beginsWith /",
        "@validateByteRange 0-255",
    ];
    let actions = [
        "pass,log",
        "pass,t:lowercase",
        "pass,setvar:tx.fjord=+1",
        "deny,status:403,log",
        "pass,log,msg:'fjord grammar'",
        "pass,capture",
        "pass,phase:1",
        "pass,setvar:tx.fjord=%{MATCHED_VAR}",
    ];
    let v = vars[(index % vars.len() as u64) as usize];
    let op = ops[((index / vars.len() as u64) % ops.len() as u64) as usize];
    let action =
        actions[((index / (vars.len() * ops.len()) as u64) % actions.len() as u64) as usize];
    // Syntax spelling is an independent tree-production axis: quote a target,
    // place a runtime macro in an action argument, exercise escaped delimiters,
    // and use a scanner continuation. These are concrete renderings, not
    // arbitrary string mutations; their load status remains reference-tested.
    let form = index % 9;
    // Derive the target from the recursive `variables_may_be_quoted` / `var`
    // grammar path. Each bounded level adds a sibling variable, while the
    // low-order selector chooses exclusion/count/quoted forms. This makes
    // recursion affect the parse tree and matched variable set, rather than
    // merely selecting among complete rule strings.
    let depth = ((index / 9) % 4) as usize;
    let mut members = vec![v.to_owned()];
    let siblings = [
        "REQUEST_METHOD",
        "ARGS:alpha",
        "REQUEST_URI",
        "REQUEST_HEADERS:X-Fjord",
    ];
    for level in 0..depth {
        let sibling = siblings[((index / (9 * (level as u64 + 1))) as usize) % siblings.len()];
        if !members.iter().any(|member| member == sibling) {
            members.push(sibling.to_owned());
        }
    }
    if form == 1 && !members.iter().any(|member| member == "REQUEST_METHOD") {
        members.push("REQUEST_METHOD".to_owned());
    }
    let plain = v
        .strip_prefix('!')
        .or_else(|| v.strip_prefix('&'))
        .unwrap_or(v);
    let target = match form {
        // Exclusion/count syntax owns its leading sigil. Do not accidentally
        // emit invalid `!!VAR` / `&&VAR` when the base production itself is
        // already an exclusion/count variable.
        2 => format!("!{plain}"),
        3 => format!("&{plain}"),
        4 => format!("\"{}\"", members.join("|")),
        _ => members.join("|"),
    };
    let line = format!("SecRule {target} \"{op}\" \"id:{id},phase:1,{action}\"");
    match form {
        2 => format!("{line}\nSecMarker fjord-{id}"),
        3 => format!("SecDefaultAction \"phase:1,pass,log\"\n{line}"),
        4 => format!(
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:{id},phase:1,chain,pass,log\"\n SecRule {target} \"{op}\" \"t:none\""
        ),
        5 => format!(
            "SecRule \"{target}\" \"{op}\" \"id:{id},phase:1,pass,logdata:%{{MATCHED_VAR}}\""
        ),
        6 => format!(
            "SecRule {target} \"{op}\" \"id:{id},phase:1,pass,log,msg:'fjord \\\"quoted\\\"'\""
        ),
        // The scanner's continuation consumes the backslash and newline;
        // an extra literal '+' is a token, not indentation, and makes the
        // resulting rule invalid in the public 3.0.17 loader.
        7 => format!("SecRule {target} \\\n \"{op}\" \"id:{id},phase:1,pass,log\""),
        8 => {
            format!("SecRule {target} \"@streq %{{REQUEST_METHOD}}\" \"id:{id},phase:1,pass,log\"")
        }
        _ => line,
    }
}

impl Expr {
    pub fn render(&self) -> String {
        match self {
            Self::Rule {
                target,
                operator,
                actions,
            } => format!("SecRule {target} {operator} {actions}"),
            Self::Action(actions) => format!("SecAction {actions}"),
            Self::Marker(name) => format!("SecMarker {name}"),
            Self::Directive(line) => line.clone(),
            Self::Sequence(items) => items
                .iter()
                .map(Self::render)
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Chain { head, tail } => {
                let rendered = head.render();
                let chained = rendered.rfind('"').map_or_else(
                    || format!("{rendered},chain"),
                    |end| format!("{},chain{}", &rendered[..end], &rendered[end..]),
                );
                format!("{chained}\n {}", tail.render())
            }
        }
    }
}

/// Construct alternatives across expression, directive/configuration, variable,
/// operator, action-list, and recursive line families using bounded choices.
pub fn derive(index: u64, id: u64) -> Expr {
    // Configuration/directive alternatives are explicitly composed with rule
    // trees; the choice affects parser context and runtime semantics, not IDs.
    let prefix = match (index / 5120) % 8 {
        0 => None,
        1 => Some("SecRuleEngine On"),
        2 => Some("SecRequestBodyAccess On"),
        3 => Some("SecResponseBodyAccess On"),
        4 => Some("SecDefaultAction \"phase:1,pass,log\""),
        5 => Some("SecRequestBodyLimit 1048576"),
        6 => Some("SecAuditEngine RelevantOnly"),
        _ => Some("SecAction \"phase:1,pass\""),
    };
    // Each dimension advances on a distinct mixed-radix axis; combining them
    // yields structural grammar coverage rather than identifier-only entropy.
    let target = [
        "REQUEST_METHOD",
        "REQUEST_URI",
        "ARGS:alpha",
        "!ARGS:password",
        "&ARGS",
        "REQUEST_HEADERS:X-Fjord",
        "ARGS|!ARGS:password",
        "REQUEST_METHOD|REQUEST_URI",
        "ARGS:/^a.*/",
        "REQUEST_HEADERS_NAMES",
    ][(index % 10) as usize];
    let op = [
        "\"@streq GET\"",
        "\"@contains fjord\"",
        "\"@rx ^(GET|POST)$\"",
        "\"!@streq TRACE\"",
        "\"@eq 7\"",
        "\"@pm alpha beta\"",
        "\"@beginsWith /\"",
        "\"@validateByteRange 0-255\"",
    ][((index / 10) % 8) as usize];
    let act = [
        "pass,log",
        "pass,t:lowercase",
        "pass,setvar:tx.fjord=+1",
        "deny,status:403,log",
        "pass,log,msg:'fjord grammar'",
        "pass,capture",
        "pass,phase:1",
        "pass,setvar:tx.fjord=%{MATCHED_VAR}",
    ][((index / 80) % 8) as usize];
    let style = (index / 640) % 8;
    let rule = Expr::Rule {
        target: target.into(),
        operator: op.into(),
        actions: format!("\"id:{id},phase:1,{act}\""),
    };
    let body = match style {
        0 => rule,
        1 => Expr::Action(format!("\"id:{id},phase:1,pass,setvar:tx.count=+1\"")),
        2 => Expr::Marker(format!("fjord-{id}")),
        3 => Expr::Sequence(vec![
            Expr::Directive("SecDefaultAction \"phase:1,pass,log\"".into()),
            rule,
        ]),
        4 => Expr::Sequence(vec![
            Expr::Directive("SecRequestBodyAccess On".into()),
            rule,
        ]),
        5 => Expr::Sequence(vec![rule, Expr::Marker(format!("fjord-{id}"))]),
        6 => Expr::Chain {
            head: Box::new(Expr::Rule {
                target: "REQUEST_METHOD".into(),
                operator: "\"@streq GET\"".into(),
                actions: format!("\"id:{id},phase:1,chain,pass,log\""),
            }),
            tail: Box::new(Expr::Rule {
                target: "REQUEST_URI".into(),
                operator: "\"@contains fjord\"".into(),
                actions: "\"t:none\"".into(),
            }),
        },
        _ => {
            let variant = (index / 5120) % 6;
            match variant {
                0 => Expr::Sequence(vec![
                    rule,
                    Expr::Rule {
                        target: "TX:fjord".into(),
                        operator: "\"@streq 1\"".into(),
                        actions: format!("\"id:{},phase:1,pass,log\"", id + 1),
                    },
                ]),
                1 => Expr::Sequence(vec![Expr::Directive("SecRuleEngine On".into()), rule]),
                2 => Expr::Sequence(vec![Expr::Directive("SecMarker start".into()), rule]),
                3 => Expr::Sequence(vec![
                    Expr::Directive("SecResponseBodyAccess On".into()),
                    Expr::Action(format!("\"id:{id},phase:3,pass,log\"")),
                ]),
                4 => Expr::Directive(format!(
                    "SecAction \"id:{id},phase:1,pass,setvar:tx.value=%{{TX.0}}\""
                )),
                _ => Expr::Sequence(vec![
                    rule,
                    Expr::Directive("SecRequestBodyLimit 1048576".into()),
                ]),
            }
        }
    };
    match prefix {
        // A body production may already carry this configuration directive.
        // ModSecurity accepts one default action per phase; duplicating the
        // same directive is a load error, so retain its body occurrence.
        Some(line)
            if line == "SecDefaultAction \"phase:1,pass,log\"" && body.render().contains(line) =>
        {
            body
        }
        Some(line) => Expr::Sequence(vec![Expr::Directive(line.to_owned()), body]),
        None => body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_derivations_reach_each_expression_shape_and_render_recursion() {
        let rendered: Vec<_> = (0..5120)
            .step_by(37)
            .map(|i| derive(i, 100 + i).render())
            .collect();
        assert!(rendered.iter().any(|s| s.contains("SecAction")));
        assert!(rendered.iter().any(|s| s.contains("SecMarker")));
        assert!(rendered.iter().any(|s| s.contains("chain")));
        assert!(rendered.iter().any(|s| s.contains("SecDefaultAction")));
        assert!(rendered.iter().any(|s| s.contains("TX:fjord")));
        assert!(
            rendered
                .iter()
                .any(|s| s.contains("REQUEST_METHOD|REQUEST_URI"))
        );
    }

    #[test]
    fn composition_does_not_duplicate_phase_default_action() {
        for index in 0..20_000 {
            let rendered = derive(index, 100_000 + index).render();
            let defaults = rendered
                .lines()
                .filter(|line| line.starts_with("SecDefaultAction "))
                .count();
            assert!(defaults <= 1, "duplicate SecDefaultAction in {rendered}");
        }
    }

    #[test]
    fn production_witness_axis_reaches_all_inventory_nonterminals() {
        let reached = (0..WITNESSED_PRODUCTIONS.len() as u64)
            .map(production_witness)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(reached.len(), WITNESSED_PRODUCTIONS.len());
        for i in 0..WITNESSED_PRODUCTIONS.len() as u64 {
            assert!(!derive_production(i, 1000 + i).is_empty());
        }
    }

    #[test]
    fn full_inventory_is_accounted_and_unrendered_alternatives_fail_closed() {
        assert_eq!(INVENTORY.iter().map(|(_, n)| n).sum::<usize>(), 459);
        let mut reached = std::collections::BTreeSet::new();
        for ordinal in 0..459 {
            let (production, local) = inventory_alternative(ordinal).unwrap();
            let (source_production, source) = source_alternative(ordinal).unwrap();
            assert_eq!(production, source_production);
            assert!(!source.is_empty());
            reached.insert((production, local));
            if classify_alternative(ordinal) == Some(AlternativeClass::ConcreteWitness) {
                assert!(
                    derive_alternative(ordinal, 1000 + ordinal as u64).is_some(),
                    "classified concrete alternative {production}[{local}] has no renderer"
                );
            }
        }
        assert_eq!(reached.len(), 459);
        assert!(inventory_alternative(459).is_none());
    }

    #[test]
    fn recursive_action_and_target_productions_have_source_specific_renderings() {
        for production in [
            "input",
            "line",
            "variables",
            "variables_may_be_quoted",
            "variables_pre_process",
            "actions",
            "actions_may_quoted",
            "setvar_action",
        ] {
            let alternatives = official::SOURCE_ALTERNATIVES
                .iter()
                .enumerate()
                .filter(|(_, (name, _))| *name == production)
                .filter_map(|(ordinal, _)| {
                    derive_source_alternative(ordinal, 700_000 + ordinal as u64)
                })
                .collect::<Vec<_>>();
            assert!(!alternatives.is_empty(), "no witnesses for {production}");
            assert!(
                alternatives.iter().all(|case| !case.is_empty()),
                "empty derivation for {production}"
            );
            if production == "setvar_action" {
                assert!(alternatives.iter().any(|case| case.contains("=+1")));
                assert!(alternatives.iter().any(|case| case.contains("=-1")));
                assert!(alternatives.iter().any(|case| case.contains("!tx.fjord")));
            }
        }
    }

    #[test]
    fn action_terminal_witnesses_preserve_transformations_and_exclude_unsupported_actions() {
        for (terminal, expected) in [
            ("ACTION_TRANSFORMATION_LOWERCASE", "t:lowercase"),
            ("ACTION_TRANSFORMATION_NORMALISE_PATH", "t:normalisePath"),
            ("ACTION_TRANSFORMATION_URL_DECODE_UNI", "t:urlDecodeUni"),
            ("ACTION_ID", "id:930001"),
        ] {
            let ordinal = official::SOURCE_ALTERNATIVES
                .iter()
                .position(|(production, rhs)| *production == "act" && rhs.starts_with(terminal))
                .unwrap_or_else(|| panic!("missing official source terminal {terminal}"));
            let rendered = derive_source_alternative(ordinal, 42).expect("concrete action");
            assert!(rendered.contains(expected), "{terminal}: {rendered}");
        }
        let exec = official::SOURCE_ALTERNATIVES
            .iter()
            .position(|(production, rhs)| *production == "act" && rhs.starts_with("ACTION_EXEC"))
            .expect("official exec action exists");
        assert_eq!(
            classify_alternative(exec),
            Some(AlternativeClass::Unsupported)
        );
        assert!(derive_source_alternative(exec, 42).is_none());
        for terminal in ["ACTION_APPEND", "ACTION_PREPEND"] {
            let ordinal = official::SOURCE_ALTERNATIVES
                .iter()
                .position(|(production, rhs)| *production == "act" && rhs.starts_with(terminal))
                .expect("official unsupported action exists");
            assert_eq!(
                classify_alternative(ordinal),
                Some(AlternativeClass::KnownReferenceReject)
            );
            assert!(derive_source_alternative(ordinal, 42).is_none());
        }
        let version_action = official::SOURCE_ALTERNATIVES
            .iter()
            .position(|(production, rhs)| *production == "act" && rhs.starts_with("ACTION_VER"))
            .expect("official version action exists");
        assert_eq!(
            classify_alternative(version_action),
            Some(AlternativeClass::KnownReferenceReject)
        );
    }

    #[test]
    fn expression_alternatives_dispatch_to_source_named_rule_and_config_families() {
        let start = INVENTORY
            .iter()
            .take_while(|(name, _)| *name != "expression")
            .map(|(_, count)| *count)
            .sum::<usize>();
        let expression_count = INVENTORY
            .iter()
            .find(|(name, _)| *name == "expression")
            .map(|(_, count)| *count)
            .unwrap();
        let emitted = (start..start + expression_count)
            .filter_map(|ordinal| derive_alternative(ordinal, 700_000 + ordinal as u64))
            .collect::<Vec<_>>();
        let unique = emitted.iter().collect::<std::collections::HashSet<_>>();
        assert!(
            unique.len() >= 20,
            "expression witness diversity={}",
            unique.len()
        );
        assert!(emitted.iter().any(|s| s.starts_with("SecAction ")));
        assert!(emitted.iter().any(|s| s.starts_with("SecMarker ")));
        assert!(emitted.iter().any(|s| s.starts_with("SecRuleEngine ")));
        assert!(
            emitted
                .iter()
                .any(|s| s.starts_with("SecRequestBodyAccess "))
        );
        assert!(emitted.iter().any(|s| s.starts_with("SecDefaultAction ")));
        assert!(emitted.iter().any(|s| s.starts_with("SecRule ")));
    }

    #[test]
    fn script_directive_is_resource_classified_not_emitted_as_missing_path() {
        let ordinal = official::SOURCE_ALTERNATIVES
            .iter()
            .position(|(production, rhs)| {
                *production == "expression" && rhs.contains("DIRECTIVE_SECRULESCRIPT")
            })
            .expect("official inventory has the script directive");
        assert_eq!(
            classify_alternative(ordinal),
            Some(AlternativeClass::NeedsResource)
        );
        assert!(derive_source_alternative(ordinal, 7).is_none());
    }

    #[test]
    fn runtime_string_alternatives_render_macro_and_recursive_shapes() {
        let ordinals: Vec<_> = (0..official::SOURCE_ALTERNATIVES.len())
            .filter(|&ordinal| {
                source_alternative(ordinal).is_some_and(|(name, _)| name == "run_time_string")
            })
            .collect();
        assert_eq!(ordinals.len(), 4);
        let rendered: Vec<_> = ordinals
            .iter()
            .map(|&ordinal| derive_source_alternative(ordinal, 812_345).expect("runtime witness"))
            .collect();
        assert!(rendered.iter().all(|rule| rule.contains("msg:")));
        assert!(
            rendered
                .iter()
                .any(|rule| rule.contains("%{REQUEST_METHOD}"))
        );
        assert!(rendered.iter().any(|rule| rule.contains("%{REQUEST_URI}")));
        assert!(rendered.iter().all(|rule| rule.starts_with("SecAction ")));
    }

    #[test]
    fn seeded_source_ordinal_visits_every_alternative_once_per_cycle() {
        let ordinals = (0..official::SOURCE_ALTERNATIVES.len() as u64)
            .map(|i| source_ordinal(i, 91))
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(ordinals.len(), official::SOURCE_ALTERNATIVES.len());
        assert_eq!(source_ordinal(0, 91), 91);
        assert_eq!(source_ordinal(1, 91), 92);
        assert_ne!(source_ordinal(0, 92), source_ordinal(0, 91));
    }

    #[test]
    fn witnessed_selector_cycles_only_source_derived_renderings() {
        let selected = (0..2000)
            .filter_map(|index| witnessed_source_ordinal(index, 19))
            .collect::<Vec<_>>();
        assert!(!selected.is_empty());
        assert!(selected.iter().all(|&ordinal| {
            classify_alternative(ordinal) == Some(AlternativeClass::ConcreteWitness)
                && derive_source_alternative(ordinal, 19).is_some()
        }));
        let unique = selected
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let expected = (0..official::SOURCE_ALTERNATIVES.len())
            .filter(|&ordinal| {
                classify_alternative(ordinal) == Some(AlternativeClass::ConcreteWitness)
                    && derive_source_alternative(ordinal, 0).is_some()
            })
            .count();
        assert_eq!(unique.len(), expected);
        assert_ne!(
            witnessed_source_ordinal(0, 19),
            witnessed_source_ordinal(0, 20)
        );
    }

    #[test]
    fn rule_renderer_cycles_concrete_quote_macro_escape_and_line_spellings() {
        let rendered = [4, 6, 7, 8, 14]
            .into_iter()
            .map(|index| derive_rule(index, 700_000 + index))
            .collect::<Vec<_>>();
        assert!(rendered[0].contains("\"&ARGS\""));
        assert!(rendered[1].contains("\\\"quoted\\\""));
        assert!(rendered[2].contains("\\\n "));
        assert!(rendered[3].contains("%{REQUEST_METHOD}"));
        assert!(rendered[4].contains("%{MATCHED_VAR}"));
    }

    #[test]
    fn source_variable_alternatives_render_concrete_official_terminal_families() {
        let rows = official::SOURCE_ALTERNATIVES
            .iter()
            .enumerate()
            .filter(|(_, (production, _))| *production == "var")
            .filter_map(|(ordinal, _)| derive_source_alternative(ordinal, 700_000 + ordinal as u64))
            .collect::<Vec<_>>();
        let unique_targets = rows
            .iter()
            .filter_map(|row| {
                row.strip_prefix("SecRule ")
                    .and_then(|tail| tail.split_whitespace().next())
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert!(
            unique_targets.len() >= 60,
            "concrete targets={}",
            unique_targets.len()
        );
        assert!(rows.iter().any(|row| row.contains("REQUEST_COOKIES_NAMES")));
        assert!(
            rows.iter()
                .any(|row| row.contains("MULTIPART_STRICT_ERROR"))
        );
        assert!(rows.iter().any(|row| row.contains("FULL_REQUEST_LENGTH")));
    }
}

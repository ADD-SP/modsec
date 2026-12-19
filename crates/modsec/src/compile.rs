//! Semantic validation and lowering into the immutable executable rule IR.

use crate::{
    LoadError, MethodOperator, NumericOperator, Rule, RuleAction, RuleCondition, RuleEngineMode,
    StringOperator,
};

/// Admit negative metadata selectors supported by the shared collection matcher.
fn validate_metadata_exclusions(
    targets: &[crate::target_list::Target<'_>],
    line: usize,
) -> Result<(), LoadError> {
    if targets.iter().any(|target| {
        !matches!(
            target.variable.to_ascii_uppercase().as_str(),
            "ARGS"
                | "ARGS_GET"
                | "ARGS_POST"
                | "REQUEST_HEADERS"
                | "RESPONSE_HEADERS"
                | "REQUEST_COOKIES"
        )
    }) {
        return Err(LoadError::unsupported(
            line,
            "metadata target exclusions support argument, header and cookie collections only",
        ));
    }
    Ok(())
}

/// Extend the same immutable collection selector used by ById, keeping original
/// positions and any precompiled target behavior intact. Negative targets never
/// contribute candidates, so they do not acquire positive-update provenance.
fn append_metadata_exclusions(
    condition: &mut RuleCondition,
    target: &str,
    line: usize,
) -> Result<(), LoadError> {
    let RuleCondition::RequestVariables {
        selectors,
        compiled_targets,
        ..
    } = condition
    else {
        return Err(LoadError::unsupported(
            line,
            "metadata target exclusion requires a simple request-variable rule",
        ));
    };
    if compiled_targets.is_none() {
        let mut collections = Vec::new();
        let mut positions = Vec::new();
        for (position, selector) in selectors.iter().enumerate() {
            if selector.is_empty() {
                continue;
            }
            let parsed = crate::target_list::parse(selector)
                .map_err(|error| LoadError::new(line, error.to_string()))?;
            if parsed.iter().any(|item| {
                matches!(
                    item.variable.to_ascii_uppercase().as_str(),
                    "REQUEST_HEADERS"
                        | "RESPONSE_HEADERS"
                        | "REQUEST_HEADERS_NAMES"
                        | "RESPONSE_HEADERS_NAMES"
                        | "ARGS"
                        | "ARGS_GET"
                        | "ARGS_POST"
                        | "ARGS_NAMES"
                        | "ARGS_GET_NAMES"
                        | "ARGS_POST_NAMES"
                        | "REQUEST_COOKIES"
                )
            }) {
                collections.push(selector.as_str());
                positions.push(position);
            }
        }
        if !collections.is_empty() {
            *compiled_targets = Some(
                crate::target_list::Compiled::new_positioned(&collections.join("|"), &positions)
                    .map_err(|error| LoadError::new(line, error.to_string()))?,
            );
        }
    }
    let count = crate::target_list::parse(target)
        .map_err(|error| LoadError::new(line, error.to_string()))?
        .len();
    let positions = (selectors.len()..selectors.len() + count).collect::<Vec<_>>();
    match compiled_targets {
        Some(compiled) => compiled.append_positioned(target, &positions),
        None => crate::target_list::Compiled::new_positioned(target, &positions)
            .map(|compiled| *compiled_targets = Some(compiled)),
    }
    .map_err(|error| LoadError::new(line, error.to_string()))
}

/// Keep a count as its own decimal candidate when appending ordinary targets.
/// Value selection must not turn the original cardinality into its members.
fn lower_updated_argument_count(
    rule: &mut Rule,
    addition: &str,
    line: usize,
) -> Result<(), LoadError> {
    let count_update = matches!(&rule.condition, RuleCondition::RequestCount { .. })
        || matches!(&rule.condition, RuleCondition::RequestVariables { selectors, .. } if selectors.first().is_some_and(|target| target.strip_prefix('&').is_some_and(|plain| ["ARGS", "ARGS_GET", "ARGS_POST"].iter().any(|family| plain.split(':').next().is_some_and(|name| name.eq_ignore_ascii_case(family))))));
    if !count_update {
        return Ok(());
    }
    let targets = crate::target_list::parse(addition)
        .map_err(|error| LoadError::new(line, error.to_string()))?;
    if targets.iter().any(|target| {
        target.excluded
            || target.selector.is_none()
            || !["ARGS", "ARGS_GET", "ARGS_POST"]
                .iter()
                .any(|family| target.variable.eq_ignore_ascii_case(family))
    }) {
        return Err(LoadError::unsupported(
            line,
            "argument count updates support positive named argument additions only",
        ));
    }
    let RuleCondition::RequestCount {
        selector,
        custom_provider,
        operator,
        parameter,
        negated,
        ..
    } = &rule.condition
    else {
        return Ok(());
    };
    let family = selector.split(':').next().unwrap_or("");
    if custom_provider.is_some()
        || !["ARGS", "ARGS_GET", "ARGS_POST"]
            .iter()
            .any(|name| family.eq_ignore_ascii_case(name))
        || rule.multi_match
        || *negated
        || rule.chain
        || rule.continuation_member
        || !rule.assignment_variables.is_empty()
        || rule.actions.iter().any(|action| match action {
            RuleAction::Custom { .. } => true,
            RuleAction::SetVar { expression } => {
                !expression
                    .get(..10)
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"setvar:TX."))
                    && !expression
                        .get(..11)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"setvar:!TX."))
            }
            _ => false,
        })
    {
        return Err(LoadError::unsupported(
            line,
            "target updates on this count condition are unsupported",
        ));
    }
    rule.condition = RuleCondition::RequestVariables {
        selectors: vec![format!("&{selector}")],
        updated_target_indices: Vec::new(),
        msg_physical_identity_indices: Vec::new(),
        custom_variables: Vec::new(),
        custom_exclusions: Vec::new(),
        geo_selectors: Vec::new(),
        compiled_targets: Some(crate::target_list::Compiled::empty()),
        operator: operator.clone(),
        parameter: parameter.clone(),
        negated: *negated,
    };
    Ok(())
}

fn parse_severity(value: &str, line: usize) -> Result<crate::Severity, LoadError> {
    let severity = match value.to_ascii_lowercase().as_str() {
        "emergency" => crate::Severity::Emergency,
        "alert" => crate::Severity::Alert,
        "critical" => crate::Severity::Critical,
        "error" => crate::Severity::Error,
        "warning" => crate::Severity::Warning,
        "notice" => crate::Severity::Notice,
        "info" => crate::Severity::Info,
        "debug" => crate::Severity::Debug,
        _ => {
            let numeric = value
                .parse::<i32>()
                .map_err(|_| LoadError::new(line, "invalid severity"))?;
            if numeric < 0 {
                return Err(LoadError::new(line, "invalid severity"));
            }
            crate::Severity::Numeric(numeric)
        }
    };
    Ok(severity)
}

/// Reject extra ordinary TX equals unless the native free-text grammar admits
/// their escaped spelling. Escape bytes remain literal runtime value bytes.
fn ordinary_tx_literal_has_extra_equals(expression: &str) -> bool {
    let Some(tail) = expression
        .get(..10)
        .filter(|prefix| prefix.eq_ignore_ascii_case("setvar:TX."))
        .map(|_| &expression[10..])
    else {
        return false;
    };
    let Ok(separator) = crate::action_list::assignment_separator(tail) else {
        return true;
    };
    let Some(separator) = separator else {
        return false;
    };
    let value = &tail[separator + 1..];
    value.contains('=') && !crate::action_list::assignment_equals_are_escaped(value)
}

/// A terminal escaped equals is literal text, not an empty TX assignment.
/// Preserve existing empty-value admission for other namespaces.
fn setvar_has_empty_rhs(expression: &str) -> bool {
    if expression
        .get(..10)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("setvar:TX."))
    {
        crate::action_list::assignment_separator(expression)
            .is_ok_and(|separator| separator.is_some_and(|index| index + 1 == expression.len()))
    } else {
        expression.ends_with('=')
    }
}

/// Remove only a matching pair of action-level delimiters. Apostrophes in an
/// unquoted setvar operand are value bytes, not decoration to trim away.
fn strip_matching_action_quotes(value: &str) -> &str {
    for quote in ['\'', '"'] {
        if value.starts_with(quote) && value.ends_with(quote) && value.len() >= quote.len_utf8() * 2
        {
            return &value[quote.len_utf8()..value.len() - quote.len_utf8()];
        }
    }
    value
}

/// Preserve the destination scanner's quoted terminal-macro boundary before
/// removing the action-level quotes. A real operation switches scanner state.
fn strip_setvar_quotes(value: &str, line: usize) -> Result<&str, LoadError> {
    let stripped = strip_matching_action_quotes(value);
    if stripped.len() != value.len()
        && stripped
            .get(..3)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("TX."))
        && crate::action_list::assignment_target_ends_in_macro(stripped)
    {
        return Err(LoadError::new(
            line,
            "quoted TX destination ends at a macro without an operation",
        ));
    }
    Ok(stripped)
}

fn is_plain_string_count_family(selector: &str) -> bool {
    let family = selector.split([':', '.']).next().unwrap_or("");
    [
        "ARGS",
        "ARGS_NAMES",
        "ARGS_GET",
        "ARGS_GET_NAMES",
        "ARGS_POST",
        "ARGS_POST_NAMES",
        "IP",
        "RESPONSE_HEADERS",
        "RESPONSE_HEADERS_NAMES",
        "RESPONSE_CONTENT_TYPE",
        "REQUEST_METHOD",
        "MODSEC_BUILD",
        "REQUEST_PROTOCOL",
        "REQUEST_URI",
        "REQUEST_URI_RAW",
        "QUERY_STRING",
    ]
    .iter()
    .any(|name| family.eq_ignore_ascii_case(name))
}

/// ModSecurity counts the underlying collection for named exclusions: the
/// exclusion list affects ordinary value selection, but not `&ARGS` cardinality.
/// Keep this deliberately limited to built-in ARGS selectors and same-family,
/// non-empty named exclusions; other target-list shapes use normal handling.
fn argument_count_family(selector: &str) -> Option<&str> {
    let mut targets = selector.split('|');
    let family = targets.next()?;
    if !family.eq_ignore_ascii_case("ARGS") {
        return None;
    }
    for target in targets {
        let excluded = target.strip_prefix('!')?;
        let (excluded_family, key) = excluded.split_once(':')?;
        if !excluded_family.eq_ignore_ascii_case(family) || key.is_empty() {
            return None;
        }
    }
    Some(family)
}

fn is_multimatch_plain_argument_count(selector: &str) -> bool {
    ["ARGS_GET", "ARGS_POST"].iter().any(|family| {
        selector.eq_ignore_ascii_case(family)
            || selector
                .get(..family.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(family))
                && selector
                    .as_bytes()
                    .get(family.len())
                    .is_some_and(|separator| *separator == b':')
    })
}

/// Reject malformed GLOBAL initcol macro syntax observed to fail at native
/// v3.0.17 load time. Ordinary, well-formed missing variables remain valid.
fn validate_global_initcol_macros(key: &str, line: usize) -> Result<(), LoadError> {
    let mut rest = key;
    while let Some(start) = rest.find("%{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(LoadError::new(line, "unterminated initcol GLOBAL macro"));
        };
        let reference = &after[..end];
        if reference.is_empty() || reference.ends_with('.') {
            return Err(LoadError::new(
                line,
                "invalid initcol GLOBAL macro reference",
            ));
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

/// Validate references in ordinary GLOBAL assignment values at load time,
/// matching native action compilation without changing other macro contexts.
fn validate_global_assignment_rhs(
    expression: &str,
    line: usize,
    variables: &crate::VariableRegistry,
) -> Result<(), LoadError> {
    let Some((destination, value)) = expression.split_once('=') else {
        return Ok(());
    };
    if !(destination
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("GLOBAL."))
        || destination
            .get(..7)
            .is_some_and(|p| p.eq_ignore_ascii_case("GLOBAL:")))
    {
        return Ok(());
    }
    let mut remaining = value;
    while let Some(start) = remaining.find("%{") {
        let after = &remaining[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(LoadError::new(line, "unterminated GLOBAL assignment macro"));
        };
        let reference = &after[..end];
        let family = reference.split(['.', ':']).next().unwrap_or("");
        let known = family.eq_ignore_ascii_case("GLOBAL")
            || family.eq_ignore_ascii_case("TX")
            || crate::variables::supports_name(family)
            || variables.get(family).is_some()
            || [
                "MATCHED_VAR",
                "MATCHED_VAR_NAME",
                "REQUEST_METHOD",
                "MODSEC_BUILD",
                "UNIQUE_ID",
                "SESSIONID",
                "WEBAPPID",
                "USERID",
                "HIGHEST_SEVERITY",
                "INBOUND_DATA_ERROR",
                "OUTBOUND_DATA_ERROR",
                "REQBODY_ERROR",
            ]
            .iter()
            .any(|name| family.eq_ignore_ascii_case(name));
        if !known || (family.eq_ignore_ascii_case("TX") && reference.len() <= family.len() + 1) {
            return Err(LoadError::new(
                line,
                format!("unknown or malformed GLOBAL assignment macro `%{{{reference}}}`"),
            ));
        }
        remaining = &after[end + 1..];
    }
    Ok(())
}

/// Syntax values emitted by the generated PEG frontend.
/// Match `std::stoi`'s decimal-prefix behavior used by v3.0.17 accuracy/maturity actions.
fn parse_stoi_prefix(value: &str) -> Option<i32> {
    let value = value.trim_start_matches(char::is_whitespace);
    let bytes = value.as_bytes();
    let sign = match bytes.first() {
        Some(b'-') => -1_i64,
        Some(b'+') => 1_i64,
        _ => 1_i64,
    };
    let start = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
    let end = bytes[start..]
        .iter()
        .position(|b| !b.is_ascii_digit())
        .map_or(bytes.len(), |n| n + start);
    if end == start {
        return None;
    }
    let magnitude = value[start..end].parse::<i64>().ok()?;
    i32::try_from(sign * magnitude).ok()
}

enum ActionUpdateFlow {
    Allow(crate::AllowScope),
    Pass,
    Redirect(String),
}

// Update redirects precede declared runtime actions in native. Admit only
// request-immutable macros here, so lowering after non-disruptive actions does
// not change expansion timing. Other macro families remain typed load errors.
fn validate_update_redirect(destination: &str, line: usize) -> Result<(), LoadError> {
    if destination.bytes().any(|byte| byte.is_ascii_control()) {
        return Err(LoadError::new(
            line,
            "unsupported control byte in update redirect",
        ));
    }
    let mut rest = destination;
    while let Some(start) = rest.find("%{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(LoadError::new(line, "unterminated update redirect macro"));
        };
        let reference = &after[..end];
        if !reference.eq_ignore_ascii_case("REQUEST_METHOD")
            && !reference.eq_ignore_ascii_case("REQUEST_URI")
            && !reference
                .split_once(['.', ':'])
                .is_some_and(|(family, key)| {
                    family.eq_ignore_ascii_case("REQUEST_HEADERS")
                        && !key.is_empty()
                        && key
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                })
        {
            return Err(LoadError::new(line, "unsupported update redirect macro"));
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

/// Reject keyed references to scalar DURATION in retained rule text.
///
/// DURATION is an unkeyed scalar; the native v3.0.17 compiler rejects the
/// keyed spellings while accepting other macros and literal text.
fn validate_retained_text(
    value: &str,
    line: usize,
    variables: &crate::VariableRegistry,
    validate_macro_families: bool,
) -> Result<(), LoadError> {
    for part in crate::retained_text::parts(value.as_bytes()) {
        let part = part.map_err(|message| LoadError::new(line, message))?;
        let crate::retained_text::Part::Macro(bytes) = part else {
            continue;
        };
        // The input is UTF-8 and ASCII token boundaries preserve its validity.
        let variable = std::str::from_utf8(&bytes[2..bytes.len() - 1])
            .map_err(|_| LoadError::new(line, "non-UTF-8 retained macro"))?;
        // RULE is a recognized macro family only when it names a member or
        // is the bare scalar. The delimiters introduce a mandatory member;
        // native rejects either empty spelling while compiling retained text.
        if variable.eq_ignore_ascii_case("RULE:") || variable.eq_ignore_ascii_case("RULE.") {
            return Err(LoadError::new(line, "RULE macro member cannot be empty"));
        }
        // Native compiles retained-text macro references when loading, rather
        // than deferring unknown variable families until a matching rule runs.
        // Keep this deliberately scoped to msg/logdata and preserve registered
        // variable extensions; runtime resolution remains governed by its own
        // provider contract.
        let family = variable.split(['.', ':']).next().unwrap_or("");
        // A keyed selector requires a non-empty member. Native compilation
        // rejects malformed known-family references (for example
        // REQUEST_HEADERS.) instead of deferring them to transaction time.
        if family.eq_ignore_ascii_case("REQUEST_HEADERS")
            && variable
                .split_once(['.', ':'])
                .is_some_and(|(_, member)| member.is_empty())
        {
            return Err(LoadError::new(
                line,
                "macro selector member cannot be empty",
            ));
        }
        let known_builtin = crate::variables::supports_name(family)
            || [
                "ARGS",
                "ARGS_COMBINED_SIZE",
                "ARGS_NAMES",
                "ARGS_GET",
                "ARGS_POST",
                "REQUEST_BODY",
                "RESPONSE_BODY",
                "REQUEST_LINE",
                "REQUEST_METHOD",
                "MODSEC_BUILD",
                "REQUEST_PROTOCOL",
                "REQUEST_URI",
                "REQUEST_URI_RAW",
                "QUERY_STRING",
                "REMOTE_ADDR",
                "REMOTE_PORT",
                "REMOTE_USER",
                "SERVER_ADDR",
                "SERVER_PORT",
                "MATCHED_VAR",
                "MATCHED_VAR_NAME",
                "TX",
                "ENV",
                "RULE",
                "GLOBAL",
                "IP",
                "SESSION",
                "USER",
                "RESOURCE",
                "DURATION",
                "HIGHEST_SEVERITY",
                "INBOUND_DATA_ERROR",
                "OUTBOUND_DATA_ERROR",
                "REQBODY_ERROR",
                "WEBAPPID",
                "UNIQUE_ID",
                "MULTIPART_NAME",
                "MULTIPART_STRICT_ERROR",
                "MULTIPART_INVALID_QUOTING",
                "MULTIPART_BOUNDARY_QUOTED",
                "MULTIPART_BOUNDARY_WHITESPACE",
                "MULTIPART_DATA_BEFORE",
                "MULTIPART_DATA_AFTER",
                "MULTIPART_DUPLICATE_PART_HEADER",
                "MULTIPART_HEADER_FOLDING",
                "MULTIPART_LF_LINE",
                "MULTIPART_CRLF_LF_LINES",
                "MULTIPART_MISSING_SEMICOLON",
                "MULTIPART_INVALID_QUOTING",
                "MULTIPART_INVALID_PART",
                "MULTIPART_INVALID_HEADER_FOLDING",
                "MULTIPART_FILE_LIMIT_EXCEEDED",
                "MULTIPART_UNMATCHED_BOUNDARY",
                "SESSIONID",
                "USERID",
            ]
            .iter()
            .any(|name| family.eq_ignore_ascii_case(name));
        if validate_macro_families
            && !variable.starts_with('&')
            // Message templates historically admitted qualified unknown
            // families until expansion. Match native load-time validation
            // for every selector form, while preserving logdata's separate
            // validation policy at its call sites.
            && !known_builtin
            && variables.get(family).is_none()
        {
            return Err(LoadError::new(
                line,
                format!("unknown retained-text macro family `{family}`"),
            ));
        }
        // Count selectors are SecRule variable selectors, not scalar macro
        // references. The native v3.0.17 retained-text parser rejects this
        // spelling during rule loading (rather than failing on a transaction).
        // Keep the check at retained-text admission only; direct SecRule
        // cardinality targets continue through their normal selector parser.
        if variable.starts_with('&') {
            return Err(LoadError::new(
                line,
                "count selectors are not valid retained-text macro references",
            ));
        }
        if variable
            .get(..8)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("DURATION"))
            && variable
                .as_bytes()
                .get(8)
                .is_some_and(|b| matches!(b, b'.' | b':'))
        {
            return Err(LoadError::new(
                line,
                "DURATION is a scalar and does not accept a key",
            ));
        }
        if variable
            .get(..12)
            .is_some_and(|family| family.eq_ignore_ascii_case("MODSEC_BUILD"))
            && variable
                .as_bytes()
                .get(12)
                .is_some_and(|b| matches!(b, b'.' | b':'))
        {
            return Err(LoadError::new(
                line,
                "MODSEC_BUILD is a scalar and does not accept a key",
            ));
        }
    }
    Ok(())
}

/// Assignment RHS macro names are compiled at load time, as in native
/// ModSecurity. A recognized variable may still fail later while resolving
/// (for example, a phase-dependent value); only an unknown name is rejected.
fn validate_assignment_macro_families(
    value: &str,
    line: usize,
    variables: &crate::VariableRegistry,
) -> Result<(), LoadError> {
    let Some((_, mut rest)) = value.split_once('=') else {
        return Ok(());
    };
    while let Some(start) = rest.find("%{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else { break };
        let selector = &after[..end];
        let macro_text = &rest[start..start + end + 3];
        if selector.contains(['.', ':']) || !crate::variables::supports_name(selector) {
            validate_retained_text(macro_text, line, variables, true)?;
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

pub(super) enum Statement {
    /// A physically empty source line. Unlike comments, this is significant to
    /// v3.0.17's omitted-action chain grammar boundary.
    BlankBoundary,
    Engine {
        value: String,
        line: usize,
    },
    ComponentSignature {
        value: String,
    },
    Rule {
        variable: String,
        operator: String,
        actions: String,
        actions_omitted: bool,
        terminal_action_eof: bool,
        terminal_physical_ending: String,
        terminal_action_padding: String,
        line: usize,
        source_path: Option<std::path::PathBuf>,
    },
    Action {
        actions: String,
        terminal_message: Option<String>,
        line: usize,
    },
    DefaultAction {
        body: String,
        line: usize,
    },
    Marker {
        name: String,
        line: usize,
    },
    TargetUpdate {
        rule_id: crate::RuleId,
        targets: String,
        line: usize,
    },
    TagTargetUpdate {
        tag: String,
        target: String,
        line: usize,
    },
    MsgTargetUpdate {
        message: String,
        target: String,
        line: usize,
    },
    RemoveById {
        operands: String,
        line: usize,
    },
    RemoveByMetadata {
        selector: String,
        by_tag: bool,
        line: usize,
    },
    ActionUpdate {
        rule_id: crate::RuleId,
        actions: String,
        line: usize,
    },
}

/// Parse the control token's tag using the v3.0.17 scanner's REMOVE_RULE_BY alphabet.
fn ctl_remove_tag(control: &str) -> Option<&str> {
    let (name, tag) = control.split_once('=')?;
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"_-.*/:;$@=()[]'".contains(&byte);
    (name.eq_ignore_ascii_case("ruleRemoveByTag") && !tag.is_empty() && tag.bytes().all(allowed))
        .then_some(tag)
}

fn parse_rule_id_selector(value: &str) -> Result<u32, ()> {
    let value = value.parse::<i32>().map_err(|_| ())?;
    u32::try_from(value).map_err(|_| ())
}

fn ctl_remove_ids(control: &str) -> Option<crate::RuleIdRemoval> {
    let (name, values) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("ruleRemoveById") || values.is_empty() {
        return None;
    }
    if values.split_ascii_whitespace().count() != 1 {
        return None;
    }
    let mut ids = Vec::new();
    let mut ranges = Vec::new();
    for value in values.split_ascii_whitespace() {
        if let Some((left, right)) = value.split_once('-') {
            if right.contains('-') {
                return None;
            }
            let start = parse_rule_id_selector(left).ok()?;
            let end = parse_rule_id_selector(right).ok()?;
            if start > end {
                return None;
            }
            ranges.push((start, end));
        } else {
            ids.push(parse_rule_id_selector(value).ok()?);
        }
    }
    if ids.is_empty() && ranges.is_empty() {
        None
    } else {
        Some((ids, ranges))
    }
}

/// Match the released scanner alphabet, then consume the first two fields as
/// v3.0.17 does. Its getline-based split keeps interior empty fields but does
/// not create a field after a final delimiter; further fields are ignored.
fn ctl_remove_target_by_tag(control: &str) -> Option<(String, String)> {
    let (name, value) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("ruleRemoveTargetByTag")
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.*/:;$@=()[]'".contains(&b))
    {
        return None;
    }
    let mut fields = value.split_terminator(';');
    let tag = fields.next()?;
    let target = fields.next()?;
    Some((tag.to_owned(), target.to_owned()))
}

fn ctl_remove_target_by_id(control: &str) -> Option<(u32, String)> {
    let (name, value) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("ruleRemoveTargetById") {
        return None;
    }
    let (id, target) = value.split_once(';')?;
    // Share the existing target-token admission with the tag control.
    let (_, target) = ctl_remove_target_by_tag(&format!("ruleRemoveTargetByTag=id;{target}"))?;
    Some((parse_rule_id_selector(id).ok()?, target))
}

fn ctl_request_body_access(control: &str) -> Option<RuleAction> {
    let (name, value) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("requestBodyAccess") {
        return None;
    }
    let access = if value.eq_ignore_ascii_case("On") {
        crate::request_body::BodyAccess::On
    } else if value.eq_ignore_ascii_case("Off") {
        crate::request_body::BodyAccess::Off
    } else {
        return None;
    };
    Some(RuleAction::SetRequestBodyAccess(access))
}

fn ctl_request_body_processor(control: &str) -> Option<RuleAction> {
    let (name, processor) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("requestBodyProcessor") {
        return None;
    }
    processor
        .eq_ignore_ascii_case("URLENCODED")
        .then_some(RuleAction::RequestBodyProcessorUrlEncoded)
        .or_else(|| {
            processor
                .eq_ignore_ascii_case("XML")
                .then_some(RuleAction::RequestBodyProcessorXml)
        })
        .or_else(|| {
            processor
                .eq_ignore_ascii_case("JSON")
                .then_some(RuleAction::RequestBodyProcessorJson)
        })
}

/// v3.0.17 parses this control as a generic Action, with no execution override.
fn ctl_force_request_body_variable(control: &str) -> Option<RuleAction> {
    let (name, value) = control.split_once('=')?;
    (name.eq_ignore_ascii_case("forceRequestBodyVariable")
        && (value.eq_ignore_ascii_case("on") || value.eq_ignore_ascii_case("off")))
    .then_some(RuleAction::ForceRequestBodyVariable)
}

fn ctl_audit_engine(control: &str) -> Option<RuleAction> {
    let (name, value) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("auditEngine") {
        return None;
    }
    let mode = match value.to_ascii_lowercase().as_str() {
        "on" => crate::AuditEngineMode::On,
        "off" => crate::AuditEngineMode::Off,
        "relevantonly" => crate::AuditEngineMode::RelevantOnly,
        _ => return None,
    };
    Some(RuleAction::SetAuditEngine(mode))
}

fn ctl_rule_engine(control: &str) -> Option<RuleAction> {
    let (name, value) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("ruleEngine") {
        return None;
    }
    let mode = match value.to_ascii_lowercase().as_str() {
        "on" => crate::RuleEngineMode::On,
        "off" => crate::RuleEngineMode::Off,
        "detectiononly" => crate::RuleEngineMode::DetectionOnly,
        _ => return None,
    };
    Some(RuleAction::SetRuleEngine(mode))
}

fn ctl_audit_log_parts(control: &str) -> Option<RuleAction> {
    let (name, value) = control.split_once('=')?;
    if !name.eq_ignore_ascii_case("auditLogParts") {
        return None;
    }
    let (add, part) = match value.as_bytes() {
        [b'+', b'B'] => (true, crate::AuditLogPart::B),
        [b'-', b'B'] => (false, crate::AuditLogPart::B),
        _ => return None,
    };
    Some(RuleAction::ModifyAuditPart { part, add })
}

/// Validate parsed statements and compile their supported semantics.
pub(crate) fn is_builtin_operator_name(name: &str) -> bool {
    let name = format!("@{name}");
    canonical_builtin_operator_name(&name).is_some()
}

fn canonical_builtin_operator_name(name: &str) -> Option<&'static str> {
    Some(match name.to_ascii_lowercase().as_str() {
        "@unconditionalmatch" => "@unconditionalMatch",
        "@geolookup" => "@geoLookup",
        "@pm" => "@pm",
        "@pmfromfile" | "@pmf" => "@pmFromFile",
        "@rx" => "@rx",
        "@rxglobal" => "@rxGlobal",
        "@verifycc" => "@verifyCC",
        "@verifyssn" => "@verifySSN",
        "@verifycpf" => "@verifyCPF",
        "@verifysvnr" => "@verifySVNR",
        "@streq" => "@streq",
        "@containsword" => "@containsWord",
        "@strmatch" => "@strmatch",
        "@validatebyterange" => "@validateByteRange",
        "@validateurlencoding" => "@validateUrlEncoding",
        "@validateutf8encoding" => "@validateUtf8Encoding",
        "@ipmatch" => "@ipMatch",
        "@ipmatchfromfile" | "@ipmatchf" | "@ipmfromfile" | "@ipmf" => "@ipMatchFromFile",
        "@detectsqli" => "@detectSQLi",
        "@detectxss" => "@detectXSS",
        "@contains" => "@contains",
        "@beginswith" => "@beginsWith",
        "@endswith" => "@endsWith",
        "@within" => "@within",
        "@eq" => "@eq",
        "@gt" => "@gt",
        "@ge" => "@ge",
        "@lt" => "@lt",
        "@le" => "@le",
        _ => return None,
    })
}

pub(super) struct CompiledRules {
    pub(super) mode: RuleEngineMode,
    pub(super) mode_was_configured: bool,
    pub(super) audit_control_active: bool,
    pub(super) rules: Vec<Rule>,
    pub(super) debug_removed_rules: Vec<crate::evaluate::RemovedRuleDebug>,
    /// Combined-source declaration lines aligned with retained rules (None for markers).
    pub(super) rule_lines: Vec<Option<usize>>,
    pub(super) component_signatures: Vec<String>,
    pub(super) declaration_lines: std::collections::HashMap<crate::RuleId, usize>,
}

pub(super) fn compile(
    statements: impl IntoIterator<Item = Statement>,
    operators: &crate::OperatorRegistry,
    variables: &crate::VariableRegistry,
    action_registry: &crate::ActionRegistry,
    transformation_registry: &crate::TransformationRegistry,
    pcre_match_limit: u32,
    mut phrase_receipts: Option<&mut Vec<crate::phrase::PhraseResourceReceipt>>,
) -> Result<CompiledRules, LoadError> {
    // Target updates are configuration directives over rules, not executable
    // statements. Resolve them only after all rule definitions have been
    // compiled so a positive update can refer forward as well as backward.
    // Keep their original order (and line) for deterministic application and
    // source-attributed diagnostics.
    let (statements, updates): (Vec<_>, Vec<_>) = statements.into_iter().partition(|statement| {
        !matches!(
            statement,
            Statement::TargetUpdate { .. }
                | Statement::TagTargetUpdate { .. }
                | Statement::MsgTargetUpdate { .. }
                | Statement::ActionUpdate { .. }
        )
    });
    // A phase default can occur after a rule declaration. Keep its transform
    // list available to rule lowering, while the ordered pass below remains
    // responsible for validating declarations and duplicate defaults.
    let mut future_phase_defaults: [Option<(
        crate::defaults::DefaultAction,
        crate::defaults::Metadata,
    )>; 5] = std::array::from_fn(|_| None);
    for statement in &statements {
        if let Statement::DefaultAction { body, .. } = statement
            && let Ok((default, metadata)) = crate::defaults::lower_with_metadata(body)
        {
            let slot = default.phase as usize - 1;
            future_phase_defaults[slot] = Some((default, metadata));
        }
    }
    let mut mode = None;
    let mut audit_control_active = false;
    let mut rules = Vec::new();
    let mut rule_lines = Vec::new();
    let mut declaration_lines = std::collections::HashMap::new();
    let mut explicit_message_ids = std::collections::HashSet::new();
    let mut explicit_severity_ids = std::collections::HashSet::new();
    let mut explicit_logdata_ids = std::collections::HashSet::new();
    let mut explicit_log_ids = std::collections::HashSet::new();
    // Keep standalone action log explicitness by declaration position: SecAction
    // IDs are not unique and cannot identify which occurrence chose logging.
    let mut standalone_action_explicit_logs = Vec::new();
    let mut ids = std::collections::HashSet::new();
    let mut phase_defaults: [Option<(crate::defaults::DefaultAction, crate::defaults::Metadata)>;
        5] = std::array::from_fn(|_| None);
    let mut component_signatures = Vec::new();
    // Startup selectors apply to the completed configuration, regardless of
    // where their directives occur relative to rule declarations.
    let mut startup_removals = Vec::new();
    let mut action_updates = Vec::new();
    let mut declared_statuses = std::collections::HashMap::new();
    // Continuations share their starter ID, so retain their declarations by
    // source position instead of overwriting the starter's status by ID.
    let mut source_statuses = std::collections::HashMap::new();
    let mut metadata_removals = Vec::new();
    let mut tag_target_updates = Vec::new();
    let mut msg_target_updates = Vec::new();
    let mut metadata_target_exclusions = Vec::new();
    // Only an immediately following SecRule can continue an explicit chain.
    let mut continuation: Option<(crate::RuleId, u8)> = None;
    // Native v3.0.17 accepts an omitted-actions terminal chain link at EOF,
    // but reports a parse error if another SecRule follows it. A quoted empty
    // action list is a distinct token and does not have this parser boundary.
    let mut omitted_terminal_chain_link = None;
    for statement in statements.into_iter().chain(updates) {
        if let Some(omitted_line) = omitted_terminal_chain_link {
            if let Statement::Rule { line, .. } = &statement {
                return Err(LoadError::new(
                    *line,
                    format!(
                        "expected end of rule chain after omitted actions on line {omitted_line}"
                    ),
                ));
            }
            omitted_terminal_chain_link = None;
        }
        match statement {
            Statement::BlankBoundary => {
                omitted_terminal_chain_link = None;
            }
            Statement::ComponentSignature { value } => {
                // Only a literal SecAction may intervene without ending an
                // ordinary pending chain. Other directives retain their
                // historical boundary semantics.
                continuation = None;
                // The native RulesSet exposes the closing quote as part of
                // each effective component entry (the opening quote is not).
                component_signatures.push(format!("{value}\""));
            }
            Statement::DefaultAction { body, line } => {
                // SecDefaultAction is an ordinary configuration directive,
                // not a chain member. Native v3.0.17 permits it between a
                // starter and its continuation; retain the pending parent
                // while applying this declaration in source order.
                let (default, metadata) =
                    crate::defaults::lower_with_metadata(&body).map_err(|e| {
                        if e.unsupported {
                            LoadError::unsupported(line, e.to_string())
                        } else {
                            LoadError::new(line, e.to_string())
                        }
                    })?;
                // Resolve inherited transforms at load time; never retain inert names.
                for name in &default.transformations {
                    crate::transformations::prepare(name, transformation_registry)
                        .map_err(|message| LoadError::new(line, message))?;
                }
                let phase_index = default.phase as usize - 1;
                if phase_defaults[phase_index].is_some() {
                    return Err(LoadError::new(
                        line,
                        format!(
                            "SecDefaultAction can only be placed once per phase; phase {} was informed already",
                            phase_index + 1
                        ),
                    ));
                }
                phase_defaults[phase_index] = Some((default, metadata));
            }
            Statement::Marker { name, line } => {
                continuation = None;
                if name.is_empty() || name.chars().any(char::is_whitespace) {
                    return Err(LoadError::new(line, "invalid SecMarker name"));
                }
                rules.push(Rule {
                    phase_default_actions: 0..0,
                    xml_namespaces: Default::default(),
                    condition: RuleCondition::Marker { name },
                    actions: Vec::new(),
                    chain: false,
                    continuation_member: false,
                    id: 0,
                    phase: 1,
                    transformations: Vec::new(),
                    multi_match: false,
                    log: false,
                    delivery_log: false,
                    message: None,
                    action_update_message: None,
                    canceled_update_redirect: false,
                    logdata: None,
                    assignment_variables: Default::default(),
                    logdata_variables: Default::default(),
                    action_update_logdata: None,
                    tags: Vec::new(),
                    chain_tag_segment_lengths: None,
                    version: None,
                    revision: None,
                    severity: None,
                    severity_updates: Vec::new(),
                    default_severity: None,
                    accuracy: None,
                    maturity: None,
                    audit_logging: None,
                    inventory_kind: None,
                    inventory_declared_id: None,
                    inventory_chained: false,
                    message_origin: None,
                });
                rule_lines.push(None);
            }
            Statement::TargetUpdate {
                rule_id,
                targets,
                line,
            } => {
                // The v3.0.17 parser stores positive updates unconditionally;
                // an unmatched ID is accepted and simply has no effect.
                // Validate the target syntax regardless of whether it matches.
                let index = rules.iter().position(|rule| rule.id == rule_id);
                let parsed = crate::target_list::parse(&targets)
                    .map_err(|_| LoadError::new(line, "invalid target update list"))?;
                let mut additions = Vec::new();
                for target in parsed {
                    let family = target.variable.to_ascii_uppercase();
                    let selector = target.selector;
                    if family == "&RESPONSE_HEADERS" && target.excluded {
                        return Err(LoadError::unsupported(
                            line,
                            "prototype supports only positive total response count",
                        ));
                    }
                    let scalar_supported = matches!(
                        family.as_str(),
                        "&RESPONSE_HEADERS"
                            | "WEBAPPID"
                            | "SESSIONID"
                            | "MATCHED_VAR"
                            | "MATCHED_VARS_NAMES"
                            | "MATCHED_VAR_NAME"
                            | "REQUEST_METHOD"
                            | "MODSEC_BUILD"
                            | "HIGHEST_SEVERITY"
                            | "REQUEST_PROTOCOL"
                            | "REQUEST_LINE"
                            | "RESPONSE_STATUS"
                            | "STATUS"
                            | "STATUS_LINE"
                            | "RESPONSE_PROTOCOL"
                            | "RESPONSE_BODY"
                            | "RESPONSE_CONTENT_TYPE"
                            | "RESPONSE_CONTENT_LENGTH"
                            | "RESPONSE_HEADERS"
                            | "RESPONSE_HEADERS_NAMES"
                            | "UNIQUE_ID"
                            | "REMOTE_ADDR"
                            | "REMOTE_HOST"
                            | "REMOTE_USER"
                            | "REMOTE_PORT"
                            | "SERVER_ADDR"
                            | "SERVER_PORT"
                            | "SERVER_NAME"
                            | "REQUEST_URI"
                            | "REQUEST_URI_RAW"
                            | "REQUEST_URI_PATH"
                            | "PATH_INFO"
                            | "REQUEST_FILENAME"
                            | "REQUEST_BASENAME"
                            | "QUERY_STRING"
                            | "REQUEST_HEADERS"
                            | "REQUEST_HEADERS_NAMES"
                            | "REQUEST_HEADERS_COUNT"
                            | "REQUEST_COOKIES"
                            | "REQUEST_COOKIES_NAMES"
                            | "REQUEST_COOKIES_COUNT"
                            | "ARGS"
                            | "ARGS_GET"
                            | "ARGS_POST"
                            | "MULTIPART_NAME"
                            | "MULTIPART_FILENAME"
                            | "MULTIPART_FILENAME_CHARSET"
                            | "MULTIPART_FILENAME_LANGUAGE"
                            | "ARGS_NAMES"
                            | "ARGS_COUNT"
                            | "ARGS_GET_NAMES"
                            | "ARGS_POST_NAMES"
                            | "ARGS_GET_COUNT"
                            | "ARGS_POST_COUNT"
                            | "ARGS_COMBINED_SIZE"
                            | "MULTIPART_STRICT_ERROR"
                            | "MULTIPART_INVALID_QUOTING"
                            | "MULTIPART_LF_LINE"
                            | "MULTIPART_CRLF_LF_LINES"
                            | "MULTIPART_BOUNDARY_QUOTED"
                            | "MULTIPART_BOUNDARY_WHITESPACE"
                            | "MULTIPART_UNMATCHED_BOUNDARY"
                            | "FILES_COMBINED_SIZE"
                    );
                    let collection = matches!(
                        family.as_str(),
                        "REQUEST_HEADERS"
                            | "REQUEST_COOKIES"
                            | "ARGS"
                            | "ARGS_GET"
                            | "ARGS_POST"
                            | "MULTIPART_PART_HEADERS"
                            | "MULTIPART_NAME"
                            | "ARGS_NAMES"
                            | "RESPONSE_HEADERS"
                    );
                    let supported = if selector.is_some() {
                        collection
                    } else {
                        scalar_supported
                    };
                    if !supported {
                        return Err(LoadError::new(
                            line,
                            "unsupported variable in target update",
                        ));
                    }
                    let exclusion = if target.excluded { "!" } else { "" };
                    additions.push(selector.map_or_else(
                        || format!("{exclusion}{}", target.variable),
                        |s| format!("{exclusion}{}:{s}", target.variable),
                    ));
                }
                if let Some(index) = index {
                    lower_updated_argument_count(&mut rules[index], &additions.join("|"), line)?;
                    match &mut rules[index].condition {
                        RuleCondition::RequestVariables {
                            selectors,
                            updated_target_indices,
                            compiled_targets,
                            ..
                        } => {
                            if compiled_targets.is_none() {
                                let collection_targets = selectors
                                    .iter()
                                    .filter(|target| {
                                        matches!(
                                            target
                                                .split(':')
                                                .next()
                                                .unwrap_or("")
                                                .to_ascii_uppercase()
                                                .as_str(),
                                            "REQUEST_HEADERS"
                                                | "RESPONSE_HEADERS"
                                                | "REQUEST_HEADERS_NAMES"
                                                | "RESPONSE_HEADERS_NAMES"
                                                | "ARGS"
                                                | "ARGS_GET"
                                                | "ARGS_POST"
                                                | "ARGS_NAMES"
                                                | "ARGS_GET_NAMES"
                                                | "ARGS_POST_NAMES"
                                                | "REQUEST_COOKIES"
                                        )
                                    })
                                    .cloned()
                                    .collect::<Vec<_>>();
                                let positions = selectors
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(position, target)| {
                                        matches!(
                                            target
                                                .split(':')
                                                .next()
                                                .unwrap_or("")
                                                .to_ascii_uppercase()
                                                .as_str(),
                                            "REQUEST_HEADERS"
                                                | "RESPONSE_HEADERS"
                                                | "REQUEST_HEADERS_NAMES"
                                                | "RESPONSE_HEADERS_NAMES"
                                                | "ARGS"
                                                | "ARGS_GET"
                                                | "ARGS_POST"
                                                | "ARGS_NAMES"
                                                | "ARGS_GET_NAMES"
                                                | "ARGS_POST_NAMES"
                                                | "REQUEST_COOKIES"
                                        )
                                        .then_some(position)
                                    })
                                    .collect::<Vec<_>>();
                                if !collection_targets.is_empty() {
                                    *compiled_targets = Some(
                                        crate::target_list::Compiled::new_positioned(
                                            &collection_targets.join("|"),
                                            &positions,
                                        )
                                        .map_err(|e| LoadError::new(line, e.to_string()))?,
                                    );
                                }
                            }
                            if let Some(compiled) = compiled_targets {
                                let mut collection_targets = Vec::new();
                                let mut positions = Vec::new();
                                for (offset, target) in additions.iter().enumerate() {
                                    let parsed = crate::target_list::parse(target)
                                        .map_err(|e| LoadError::new(line, e.to_string()))?;
                                    for item in parsed {
                                        if matches!(
                                            item.variable.to_ascii_uppercase().as_str(),
                                            "REQUEST_HEADERS"
                                                | "RESPONSE_HEADERS"
                                                | "REQUEST_HEADERS_NAMES"
                                                | "RESPONSE_HEADERS_NAMES"
                                                | "ARGS"
                                                | "ARGS_GET"
                                                | "ARGS_POST"
                                                | "ARGS_NAMES"
                                                | "ARGS_GET_NAMES"
                                                | "ARGS_POST_NAMES"
                                                | "REQUEST_COOKIES"
                                        ) {
                                            collection_targets.push(target.to_owned());
                                            positions.push(selectors.len() + offset);
                                        }
                                    }
                                }
                                if !collection_targets.is_empty() {
                                    compiled
                                        .append_positioned(
                                            &collection_targets.join("|"),
                                            &positions,
                                        )
                                        .map_err(|e| LoadError::new(line, e.to_string()))?;
                                }
                            }
                            // Keep provenance alongside the appended selectors. The
                            // evaluator uses these positions to distinguish original
                            // match metadata from a candidate supplied by an update.
                            updated_target_indices
                                .extend(selectors.len()..selectors.len() + additions.len());
                            selectors.extend(additions);
                            // A scalar-only rule has no compiled collection IR yet. Build
                            // it from the post-update selector list so exclusions can
                            // suppress newly added candidates just like exclusions on
                            // rules that originally targeted a collection.
                            if compiled_targets.is_none() {
                                let mut collection_targets = Vec::new();
                                let mut positions = Vec::new();
                                for (position, target) in selectors.iter().enumerate() {
                                    let parsed = crate::target_list::parse(target)
                                        .map_err(|e| LoadError::new(line, e.to_string()))?;
                                    if parsed.iter().any(|item| {
                                        matches!(
                                            item.variable.to_ascii_uppercase().as_str(),
                                            "REQUEST_HEADERS"
                                                | "RESPONSE_HEADERS"
                                                | "REQUEST_HEADERS_NAMES"
                                                | "RESPONSE_HEADERS_NAMES"
                                                | "ARGS"
                                                | "ARGS_GET"
                                                | "ARGS_POST"
                                                | "ARGS_NAMES"
                                                | "ARGS_GET_NAMES"
                                                | "ARGS_POST_NAMES"
                                                | "REQUEST_COOKIES"
                                        )
                                    }) {
                                        collection_targets.push(target.as_str());
                                        positions.push(position);
                                    }
                                }
                                if !collection_targets.is_empty() {
                                    *compiled_targets = Some(
                                        crate::target_list::Compiled::new_positioned(
                                            &collection_targets.join("|"),
                                            &positions,
                                        )
                                        .map_err(|e| LoadError::new(line, e.to_string()))?,
                                    );
                                }
                            }
                            if let Some(compiled) = compiled_targets {
                                compiled
                                    .record_update_regex_exclusions(&targets)
                                    .map_err(|error| LoadError::new(line, error.to_string()))?;
                            }
                        }
                        _ => {
                            return Err(LoadError::new(
                                line,
                                "target update requires a request-variable rule",
                            ));
                        }
                    }
                }
            }
            Statement::TagTargetUpdate { tag, target, line } => {
                continuation = None;
                tag_target_updates.push((tag, target, line));
            }
            Statement::MsgTargetUpdate {
                message,
                target,
                line,
            } => {
                continuation = None;
                msg_target_updates.push((message, target, line));
            }
            Statement::RemoveById { operands, line } => {
                continuation = None;
                let mut selected = Vec::new();
                // Tab-separated ordinary decimals remain one ASCII-space
                // group in the release parser. Only its decimal prefix selects
                // an ID; range endpoints follow the same bounded grammar.
                let parse_endpoint = |value: &str| {
                    let value = if value.contains('\t') {
                        crate::statement::parse_static_id_tab_decimal(value).map_err(|_| ())?
                    } else {
                        value
                    };
                    parse_rule_id_selector(value)
                };
                for group in operands.split(',') {
                    let parts = crate::statement::parse_static_id_operands(group.trim())
                        .map_err(|_| LoadError::new(line, "invalid SecRuleRemoveById operand"))?;
                    for part in parts {
                        let (a, b) = part
                            .split_once('-')
                            .map_or((part, None), |(a, b)| (a, Some(b)));
                        let start = parse_endpoint(a).map_err(|_| {
                            LoadError::new(line, "invalid SecRuleRemoveById operand")
                        })?;
                        let end = b
                            .map(|v| {
                                parse_endpoint(v).map_err(|_| {
                                    LoadError::new(line, "invalid SecRuleRemoveById range")
                                })
                            })
                            .transpose()?
                            .unwrap_or(start);
                        if start > end {
                            return Err(LoadError::new(line, "invalid SecRuleRemoveById range"));
                        }
                        selected.push((start, end));
                    }
                }
                startup_removals.extend(selected);
            }
            Statement::RemoveByMetadata {
                selector,
                by_tag,
                line,
            } => {
                continuation = None;
                if selector.is_empty() {
                    return Err(LoadError::new(
                        line,
                        "rule metadata selector must not be empty",
                    ));
                }
                metadata_removals.push((selector, by_tag));
            }
            Statement::ActionUpdate {
                rule_id,
                actions,
                line,
            } => {
                let ending_len = actions.len() - actions.trim_end_matches(['\r', '\n']).len();
                let ending = &actions[actions.len() - ending_len..];
                let parsed = crate::action_list::parse(actions.trim_end_matches(['\r', '\n']))
                    .map_err(|e| LoadError::new(line, e.to_string()))?;
                let mut message = None;
                let mut severity = None;
                let mut updated_tags = Vec::new();
                let mut logdata = None;
                let mut updated_log = None;
                let mut updated_setvars = Vec::new();
                let mut updated_flow = Vec::new();
                let mut updated_transformations = Vec::new();
                let mut reset_updated_transformations = false;
                for entry in parsed {
                    if entry.name.eq_ignore_ascii_case("allow") {
                        let argument = entry.argument.map(strip_matching_action_quotes);
                        updated_flow.push(ActionUpdateFlow::Allow(
                            crate::AllowScope::parse(argument).ok_or_else(|| {
                                LoadError::new(line, "allow accepts only phase or request")
                            })?,
                        ));
                    } else if entry.name.eq_ignore_ascii_case("pass") {
                        if entry.argument.is_some() {
                            return Err(LoadError::new(line, "pass takes no argument"));
                        }
                        updated_flow.push(ActionUpdateFlow::Pass);
                    } else if entry.name.eq_ignore_ascii_case("redirect") {
                        let destination = entry
                            .argument
                            .map(strip_matching_action_quotes)
                            .filter(|value| !value.is_empty())
                            .ok_or_else(|| {
                                LoadError::new(line, "redirect requires a destination")
                            })?;
                        validate_update_redirect(destination, line)?;
                        // This is inert host metadata, not a URL to fetch. Ordinary
                        // redirect admission remains separate from this update path.
                        updated_flow.push(ActionUpdateFlow::Redirect(destination.to_owned()));
                    } else if entry.name.eq_ignore_ascii_case("msg") {
                        let value = entry.argument.unwrap_or("").trim_matches(['\'', '"']);
                        if value.is_empty() {
                            return Err(LoadError::new(line, "msg requires a non-empty value"));
                        }
                        validate_retained_text(value, line, variables, true)?;
                        message = Some(format!("{value}{ending}"));
                    } else if entry.name.eq_ignore_ascii_case("severity") {
                        let value = entry.argument.unwrap_or("");
                        severity = Some(parse_severity(value, line)?);
                    } else if entry.name.eq_ignore_ascii_case("logdata") {
                        let value = entry.argument.unwrap_or("").trim_matches(['\'', '"']);
                        if value.is_empty() {
                            return Err(LoadError::new(line, "logdata requires a non-empty value"));
                        }
                        validate_retained_text(value, line, variables, true)?;
                        logdata = Some(value.to_owned());
                    } else if entry.name.eq_ignore_ascii_case("log") {
                        if entry.argument.is_some() {
                            return Err(LoadError::new(line, "log takes no argument"));
                        }
                        updated_log = Some(true);
                    } else if entry.name.eq_ignore_ascii_case("nolog") {
                        if entry.argument.is_some() {
                            return Err(LoadError::new(line, "nolog takes no argument"));
                        }
                        updated_log = Some(false);
                    } else if entry.name.eq_ignore_ascii_case("t") {
                        let value = entry.argument.unwrap_or("").trim_matches(['\'', '"']);
                        if value.eq_ignore_ascii_case("none") {
                            updated_transformations.clear();
                            reset_updated_transformations = true;
                        } else {
                            updated_transformations.push(
                                crate::transformations::prepare(value, transformation_registry)
                                    .map_err(|message| LoadError::new(line, message))?,
                            );
                        }
                    } else if entry.name.eq_ignore_ascii_case("tag") {
                        let tag = entry.argument.unwrap_or("").trim_matches(['\'', '"']);
                        if tag.is_empty() {
                            return Err(LoadError::new(line, "tag requires a non-empty value"));
                        }
                        validate_retained_text(tag, line, variables, false)?;
                        updated_tags.push(format!("{tag}{ending}"));
                    } else if entry.name.eq_ignore_ascii_case("setvar")
                        || entry
                            .name
                            .get(..7)
                            .is_some_and(|p| p.eq_ignore_ascii_case("setvar:"))
                    {
                        // Action updates compile ordinary literal TX assignments through
                        // the same runtime action path as declared actions. Other setvar
                        // namespaces/expressions remain outside this supported increment.
                        let raw = if entry.name.eq_ignore_ascii_case("setvar") {
                            entry.argument.unwrap_or("")
                        } else {
                            &entry.name[7..]
                        };
                        let raw = strip_setvar_quotes(raw, line)?;
                        let normalized = format!("setvar:{raw}");
                        if !normalized
                            .get(..10)
                            .is_some_and(|p| p.eq_ignore_ascii_case("setvar:TX."))
                            || !raw.contains('=')
                            || setvar_has_empty_rhs(&normalized)
                            || ordinary_tx_literal_has_extra_equals(&normalized)
                        {
                            return Err(LoadError::new(
                                line,
                                "unsupported or invalid action-update setvar",
                            ));
                        }
                        updated_setvars.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
                        });
                    } else {
                        return Err(LoadError::new(
                            line,
                            format!("unsupported rule-update action `{}`", entry.name),
                        ));
                    }
                }
                action_updates.push((
                    rule_id,
                    updated_transformations,
                    reset_updated_transformations,
                    message,
                    severity,
                    updated_tags,
                    logdata,
                    updated_log,
                    updated_setvars,
                    updated_flow,
                ));
            }
            Statement::Action {
                actions,
                terminal_message,
                line,
            } => {
                // A literal SecAction is independent but native parsing keeps
                // an ordinary chain pending across it.
                let mut id = None;
                let mut phase = None;
                let (mut log, mut message, mut logdata) = (true, None, None);
                let mut explicit_log = false;
                let mut delivery_log_override = None;
                // Keep the explicitly requested audit policy as message
                // metadata; audit actions also change message retention below.
                let mut audit_logging = None;
                let (mut tags, mut version, mut revision, mut severity) =
                    (Vec::new(), None, None, None);
                let (mut accuracy, mut maturity) = (None, None);
                let mut accuracy_was_quoted = None;
                let mut unquoted_metadata_first_was_accuracy = None;
                let mut compiled = Vec::new();
                let mut disruptive = None;
                let mut status = None;
                let mut block = false;
                let parsed = if actions.is_empty() && terminal_message.is_some() {
                    Vec::new()
                } else {
                    crate::action_list::parse(&actions)
                        .map_err(|cause| LoadError::action_list(line, &actions, cause))?
                };
                for entry in parsed {
                    let action = entry.name;
                    let raw_argument = entry.argument;
                    let argument = entry.argument.map(strip_matching_action_quotes);
                    if action.eq_ignore_ascii_case("id") {
                        let v = argument.unwrap_or("");
                        id = Some(
                            v.parse::<crate::RuleId>()
                                .map_err(|cause| LoadError::invalid_rule_id(line, cause))?,
                        );
                    } else if action.eq_ignore_ascii_case("phase") {
                        let v = argument.unwrap_or("");
                        phase = Some(if v == "0" {
                            0
                        } else {
                            crate::defaults::Phase::parse(v)
                                .filter(|p| *p != crate::defaults::Phase::Connection)
                                .map(|p| p as u8)
                                .ok_or_else(|| LoadError::new(line, "invalid phase"))?
                        });
                    } else if action == "allow" {
                        disruptive = Some(RuleAction::Allow(
                            crate::AllowScope::parse(argument).ok_or_else(|| {
                                LoadError::new(line, "allow accepts only phase or request")
                            })?,
                        ));
                    } else if (action.eq_ignore_ascii_case("deny")
                        || action.eq_ignore_ascii_case("drop"))
                        && raw_argument.is_none()
                    {
                        disruptive = Some(RuleAction::Deny { status: 403 });
                    } else if action.eq_ignore_ascii_case("redirect") {
                        let path = argument.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "redirect requires a non-empty destination")
                        })?;
                        validate_retained_text(path, line, variables, true)?;
                        disruptive = Some(RuleAction::Redirect {
                            path: path.to_owned(),
                            status: 302,
                            expand: false,
                        });
                    } else if action == "block" && raw_argument.is_none() {
                        block = true;
                    } else if action == "status" {
                        status = Some(
                            argument
                                .unwrap_or("")
                                .parse::<u16>()
                                .ok()
                                .filter(|value| (100..=599).contains(value))
                                .ok_or_else(|| LoadError::new(line, "invalid status"))?,
                        );
                    } else if action == "pass" {
                        disruptive = Some(RuleAction::Pass);
                    } else if action == "skip" {
                        // SecAction participates in the ordinary phase rule
                        // sequence; its skip count is consumed by the same
                        // evaluator as a matching SecRule.
                        let raw = raw_argument.unwrap_or("");
                        if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
                            return Err(LoadError::new(line, "invalid skip argument"));
                        }
                        let count = raw
                            .parse::<usize>()
                            .map_err(|_| LoadError::new(line, "invalid skip argument"))?;
                        compiled.push(RuleAction::Skip { count });
                    } else if action.eq_ignore_ascii_case("log") {
                        if raw_argument.is_some() {
                            return Err(LoadError::new(line, "log takes no argument"));
                        }
                        log = true;
                        delivery_log_override = Some(true);
                        explicit_log = true;
                    } else if action.eq_ignore_ascii_case("nolog") {
                        if raw_argument.is_some() {
                            return Err(LoadError::new(line, "nolog takes no argument"));
                        }
                        log = false;
                        delivery_log_override = Some(false);
                        explicit_log = true;
                    } else if action == "auditlog" {
                        if entry.argument.is_some() {
                            return Err(LoadError::new(line, "auditlog takes no argument"));
                        }
                        log = true;
                        delivery_log_override = Some(true);
                        explicit_log = true;
                        audit_logging = Some(true);
                    } else if action == "noauditlog" {
                        if entry.argument.is_some() {
                            return Err(LoadError::new(line, "noauditlog takes no argument"));
                        }
                        log = false;
                        delivery_log_override = Some(false);
                        explicit_log = true;
                        audit_logging = Some(false);
                    } else if action.eq_ignore_ascii_case("msg") {
                        if argument == Some("") {
                            return Err(LoadError::new(line, "msg requires a non-empty value"));
                        }
                        if let Some(value) = argument {
                            validate_retained_text(value, line, variables, true)?;
                        }
                        message = raw_argument
                            .map(strip_matching_action_quotes)
                            .map(str::to_owned);
                    } else if action.eq_ignore_ascii_case("logdata") {
                        if argument == Some("") {
                            return Err(LoadError::new(line, "logdata requires a non-empty value"));
                        }
                        if let Some(value) = argument {
                            validate_retained_text(value, line, variables, true)?;
                        }
                        logdata = argument.map(str::to_owned);
                    } else if action.eq_ignore_ascii_case("tag") {
                        let tag = argument.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "tag requires a non-empty value")
                        })?;
                        validate_retained_text(tag, line, variables, false)?;
                        tags.push(tag.to_owned());
                    } else if action.eq_ignore_ascii_case("ver") {
                        let ver = argument.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "ver requires a non-empty value")
                        })?;
                        version = Some(ver.to_owned());
                    } else if action.eq_ignore_ascii_case("rev") {
                        let rev = argument.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "rev requires a non-empty value")
                        })?;
                        revision = Some(rev.to_owned());
                    } else if action.eq_ignore_ascii_case("severity") {
                        let v = argument
                            .filter(|v| !v.is_empty())
                            .ok_or_else(|| LoadError::new(line, "severity requires a value"))?;
                        severity = Some(parse_severity(v, line)?);
                    } else if action.eq_ignore_ascii_case("accuracy")
                        || action.eq_ignore_ascii_case("maturity")
                    {
                        let v = argument.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, format!("{action} requires a value"))
                        })?;
                        let parsed = parse_stoi_prefix(v)
                            .ok_or_else(|| LoadError::new(line, format!("invalid {action}")))?;
                        // The first bare numeric token owns the remaining
                        // source text. It updates its own field, independently
                        // of preceding quoted metadata (including that field).
                        // Later bare entries are operand text, not actions.
                        let quoted = entry.argument.is_some_and(|raw| {
                            raw.starts_with(['\'', '"']) && raw.ends_with(['\'', '"'])
                        });
                        if action.eq_ignore_ascii_case("accuracy") {
                            accuracy_was_quoted.get_or_insert(quoted);
                        } else if quoted && accuracy_was_quoted == Some(false) {
                            return Err(LoadError::new(
                                line,
                                "quoted maturity following unquoted accuracy is invalid",
                            ));
                        }
                        if quoted {
                            if action.eq_ignore_ascii_case("accuracy") {
                                accuracy.get_or_insert(parsed);
                            } else {
                                maturity.get_or_insert(parsed);
                            }
                        } else if unquoted_metadata_first_was_accuracy.is_none() {
                            let first_is_accuracy = action.eq_ignore_ascii_case("accuracy");
                            unquoted_metadata_first_was_accuracy = Some(first_is_accuracy);
                            if first_is_accuracy {
                                accuracy = Some(parsed);
                            } else {
                                maturity = Some(parsed);
                            }
                        } else if unquoted_metadata_first_was_accuracy == Some(false) {
                            // An unquoted maturity initializes the first bare
                            // metadata action; later bare actions do not replace
                            // it. The scanner's `FREE_TEXT_QUOTE` rule also
                            // consumes commas, so its tokenization is not a
                            // generic comma-separated metadata slot.
                        }
                    } else if (action.eq_ignore_ascii_case("t")
                        && argument.is_some_and(|value| value.eq_ignore_ascii_case("none")))
                        || action
                            .get(..2)
                            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("t:"))
                    {
                    } else if action.eq_ignore_ascii_case("ctl") {
                        let Some(control) = argument else {
                            return Err(LoadError::new(line, "malformed ctl action"));
                        };
                        // The released lexer permits separator whitespace before a
                        // comma, but not a terminal whitespace token after this ctl.
                        if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("ruleEngine"))
                            && !actions[entry.span.end..].is_empty()
                            && actions[entry.span.end..].trim().is_empty()
                        {
                            return Err(LoadError::new(
                                line,
                                "invalid terminal ctl ruleEngine whitespace",
                            ));
                        }
                        if let Some((ids, ranges)) = ctl_remove_ids(control) {
                            compiled.push(RuleAction::RemoveById { ids, ranges });
                        } else if let Some((id, target)) = ctl_remove_target_by_id(control) {
                            compiled.push(RuleAction::RemoveTargetById { id, target });
                        } else if let Some((tag, target)) = ctl_remove_target_by_tag(control) {
                            compiled.push(RuleAction::RemoveTargetByTag { tag, target });
                        } else if let Some(tag) = ctl_remove_tag(control) {
                            compiled.push(RuleAction::RemoveByTag {
                                tag: tag.to_owned(),
                            });
                        } else if let Some(access) = ctl_request_body_access(control) {
                            compiled.push(access);
                        } else if let Some(processor) = ctl_request_body_processor(control) {
                            compiled.push(processor);
                        } else if let Some(force) = ctl_force_request_body_variable(control) {
                            compiled.push(force);
                        } else if let Some(policy) = ctl_audit_engine(control) {
                            // Native initializes an Off writer when a loaded control can
                            // enable auditing, even if its rule never executes.
                            audit_control_active |= !matches!(
                                policy,
                                RuleAction::SetAuditEngine(crate::AuditEngineMode::Off)
                            );
                            compiled.push(policy);
                        } else if let Some(mode) = ctl_rule_engine(control) {
                            compiled.push(mode);
                        } else if let Some(parts) = ctl_audit_log_parts(control) {
                            compiled.push(parts);
                        } else if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("auditEngine"))
                        {
                            return Err(LoadError::new(line, "invalid ctl auditEngine value"));
                        } else if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("ruleEngine"))
                        {
                            return Err(LoadError::new(line, "invalid ctl ruleEngine value"));
                        } else if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("auditLogParts"))
                        {
                            return Err(LoadError::new(
                                line,
                                "invalid ctl auditLogParts value (supported: +B, -B)",
                            ));
                        } else if control.split_once('=').is_some_and(|(name, _)| {
                            name.eq_ignore_ascii_case("requestBodyProcessor")
                        }) {
                            return Err(LoadError::unsupported(
                                line,
                                "unsupported request body processor",
                            ));
                        } else if control.split_once('=').is_some_and(|(name, _)| {
                            name.eq_ignore_ascii_case("forceRequestBodyVariable")
                        }) {
                            return Err(LoadError::new(
                                line,
                                "invalid forceRequestBodyVariable value",
                            ));
                        } else {
                            return Err(LoadError::new(
                                line,
                                "unsupported or malformed ctl action",
                            ));
                        }
                    } else if action.eq_ignore_ascii_case("setenv") {
                        let expression = argument
                            .ok_or_else(|| LoadError::new(line, "setenv requires an operand"))?;
                        compiled.push(RuleAction::SetEnv {
                            expression: expression.as_bytes().to_vec(),
                        });
                    } else if action.eq_ignore_ascii_case("setvar")
                        || action
                            .get(..7)
                            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("setvar:"))
                    {
                        let raw = if action.eq_ignore_ascii_case("setvar") {
                            raw_argument.unwrap_or("")
                        } else {
                            &action[7..]
                        };
                        // Quote decoration belongs to the setvar item only
                        // when its value begins with that quote. After a
                        // comma terminates a quoted setvar, the next item can
                        // end in the still-open outer quote; that trailing
                        // apostrophe is literal data in the native scanner.
                        let raw = if raw.starts_with('\'') && !raw.ends_with('\'') {
                            &raw[1..]
                        } else if raw.starts_with(['\'', '"']) {
                            strip_setvar_quotes(raw, line)?
                        } else {
                            raw
                        };
                        let normalized = format!("setvar:{raw}");
                        validate_global_assignment_rhs(raw, line, variables)?;
                        validate_assignment_macro_families(raw, line, variables)?;
                        if setvar_has_empty_rhs(&normalized) {
                            return Err(LoadError::new(line, "empty setvar assignment value"));
                        }
                        if ordinary_tx_literal_has_extra_equals(&normalized) {
                            return Err(LoadError::new(
                                line,
                                "unquoted equals in ordinary TX setvar literal value",
                            ));
                        }
                        compiled.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
                        });
                    } else if action
                        .get(..9)
                        .is_some_and(|p| p.eq_ignore_ascii_case("expirevar"))
                    {
                        let value = if action.eq_ignore_ascii_case("expirevar") {
                            argument.unwrap_or("")
                        } else {
                            action.get(10..).unwrap_or("")
                        }
                        .trim_matches(['\'', '"']);
                        if value.is_empty() {
                            return Err(LoadError::new(line, "invalid expirevar action"));
                        }
                        compiled.push(RuleAction::ExpireVar {
                            expression: value.as_bytes().to_vec(),
                        });
                    } else if action == "initcol" {
                        // Native action syntax permits a quoted collection key
                        // inside the enclosing quoted action list (e.g.
                        // initcol:ip='127.0.0.1'). The action-list scanner keeps
                        // those inner quotes in the argument.
                        let value = argument.unwrap_or("").trim_matches(['\'', '"']);
                        if let Some(key) = value.strip_prefix("ip=") {
                            if key.is_empty() {
                                return Err(LoadError::new(
                                    line,
                                    "initcol IP key must be a nonempty literal",
                                ));
                            }
                            compiled.push(RuleAction::InitIp {
                                key: key.as_bytes().to_vec(),
                            });
                        } else if let Some(key) = value.strip_prefix("global=") {
                            if key.is_empty() {
                                return Err(LoadError::new(
                                    line,
                                    "initcol GLOBAL key must be nonempty",
                                ));
                            }
                            validate_global_initcol_macros(key, line)?;
                            compiled.push(RuleAction::InitGlobal {
                                key: key.as_bytes().to_vec(),
                            });
                        } else if let Some(key) = value.strip_prefix("resource=") {
                            if key.is_empty() {
                                return Err(LoadError::new(
                                    line,
                                    "initcol RESOURCE key must be a nonempty literal",
                                ));
                            }
                            compiled.push(RuleAction::InitResource {
                                key: key.as_bytes().to_vec(),
                            });
                        } else {
                            return Err(LoadError::new(
                                line,
                                "only initcol:ip=..., initcol:global=..., and initcol:resource=... are supported",
                            ));
                        }
                    } else if action == "setrsc" {
                        let key = argument.unwrap_or("").trim_matches(['\'', '"']);
                        if key.is_empty() {
                            return Err(LoadError::new(
                                line,
                                "setrsc requires a nonempty resource key",
                            ));
                        }
                        compiled.push(RuleAction::SetResourceKey {
                            key: key.as_bytes().to_vec(),
                        });
                    } else if action == "setuid" {
                        let id = argument.unwrap_or("").trim_matches(['\'', '"']);
                        if id.is_empty() {
                            return Err(LoadError::new(line, "setuid requires a nonempty user id"));
                        }
                        compiled.push(RuleAction::SetUserId {
                            id: id.as_bytes().to_vec(),
                        });
                    } else if action == "setsid" {
                        let id = argument.unwrap_or("").trim_matches(['\'', '"']);
                        if id.is_empty() {
                            return Err(LoadError::new(
                                line,
                                "setsid requires a nonempty session id",
                            ));
                        }
                        compiled.push(RuleAction::SetSessionId {
                            id: id.as_bytes().to_vec(),
                        });
                    } else {
                        if let Some(custom) = action_registry.get(entry.name) {
                            if let Some(value) = argument {
                                if !custom.supports_arguments() {
                                    return Err(LoadError::unsupported(
                                        line,
                                        format!(
                                            "action `{}` does not accept arguments",
                                            entry.name
                                        ),
                                    ));
                                }
                                let literal = value.trim_matches(['\'', '"']);
                                if literal.is_empty() {
                                    return Err(LoadError::new(
                                        line,
                                        format!(
                                            "action `{}` argument must not be empty",
                                            entry.name
                                        ),
                                    ));
                                }
                                if literal.contains('%') {
                                    return Err(LoadError::unsupported(
                                        line,
                                        "action arguments must be literal",
                                    ));
                                }
                                compiled.push(RuleAction::Custom {
                                    action: custom,
                                    argument: Some(literal.to_owned()),
                                });
                            } else {
                                compiled.push(RuleAction::Custom {
                                    action: custom,
                                    argument: None,
                                });
                            }
                        } else {
                            return Err(LoadError::unsupported(
                                line,
                                format!("unsupported action `{action}`"),
                            ));
                        }
                    }
                }
                if terminal_message.is_some() {
                    message = terminal_message;
                }
                // A standalone SecAction may omit id entirely. Zero is only
                // the private sentinel for an absent ID; explicit zero remains
                // invalid below and must never be exposed as a rule identity.
                let id_was_explicit = id.is_some();
                let id = id.unwrap_or(0);
                // Native SecAction rules default to request headers (phase 1), independent
                // of SecDefaultAction declarations; those defaults affect actions,
                // not scheduling.
                let phase = phase.unwrap_or(1);
                let default = future_phase_defaults
                    .get(phase.clamp(1, 5) as usize - 1)
                    .and_then(Option::as_ref);
                if block
                    && disruptive.is_none()
                    && default
                        .is_some_and(|d| d.0.disruptive == crate::defaults::DisruptiveAction::Deny)
                {
                    disruptive = Some(RuleAction::Deny { status: 403 });
                }
                if let Some(status) = status {
                    declared_statuses.insert(id, status);
                }
                if let Some(mut action) = disruptive {
                    if let RuleAction::Deny { status: value } = &mut action {
                        *value = status
                            .or_else(|| default.map(|d| d.0.status))
                            .unwrap_or(403);
                    }
                    if let RuleAction::Redirect { status: value, .. } = &mut action {
                        *value = status
                            .or_else(|| default.map(|d| d.0.status))
                            .filter(|value| (301..=307).contains(value))
                            .unwrap_or(302);
                    }
                    if let RuleAction::Deny { status: 200 } = action {
                        action = RuleAction::Deny { status: 403 };
                    }
                    compiled.push(action);
                }
                // SecAction inherits default assignments in the completed phase
                // table below; its log decision also inherits unless explicitly
                // overridden. This mirrors SecRule's declaration-time default
                // selection while leaving action updates and callbacks intact.
                if !explicit_log
                    && let Some((default, _)) = phase_defaults
                        .get(phase.saturating_sub(1) as usize)
                        .and_then(Option::as_ref)
                {
                    log = default.log;
                }
                // v3.0.17 does not apply the SecRule ID uniqueness check to
                // SecAction declarations. In particular, repeated includes
                // containing SecAction retain both actions; the `ids` set is
                // populated and checked only for conditional SecRule entries.
                if !(0..=5).contains(&phase) {
                    return Err(LoadError::new(line, "invalid SecAction id or phase"));
                }
                // Retained SecAction messages have the declaration's source
                // location too. Keep this alongside ordinary rule origins;
                // the transaction later enriches message context by rule ID.
                declaration_lines.insert(id, line);
                if explicit_log {
                    explicit_log_ids.insert(id);
                }
                standalone_action_explicit_logs.push((rules.len(), explicit_log));
                if logdata.is_some() {
                    explicit_logdata_ids.insert(id);
                }
                rules.push(Rule {
                    phase_default_actions: 0..0,
                    xml_namespaces: Default::default(),
                    condition: RuleCondition::Always,
                    actions: compiled,
                    chain: false,
                    continuation_member: false,
                    id,
                    phase,
                    transformations: Vec::new(),
                    multi_match: false,
                    log,
                    delivery_log: delivery_log_override.unwrap_or(log),
                    message,
                    action_update_message: None,
                    canceled_update_redirect: false,
                    logdata,
                    assignment_variables: Default::default(),
                    logdata_variables: Default::default(),
                    action_update_logdata: None,
                    tags,
                    chain_tag_segment_lengths: None,
                    version,
                    revision,
                    severity,
                    severity_updates: Vec::new(),
                    default_severity: phase_defaults[(phase.clamp(1, 5) as usize) - 1]
                        .as_ref()
                        .and_then(|d| d.1.severity.clone()),
                    accuracy,
                    maturity,
                    audit_logging,
                    inventory_kind: Some(crate::EnrolledRuleKind::SecAction),
                    inventory_declared_id: id_was_explicit.then_some(id),
                    inventory_chained: false,
                    message_origin: None,
                });
                rule_lines.push(Some(line));
            }
            Statement::Engine { value, line } => {
                continuation = None;
                mode = Some(match value.to_ascii_lowercase().as_str() {
                    "on" => RuleEngineMode::On,
                    "off" => RuleEngineMode::Off,
                    "detectiononly" => RuleEngineMode::DetectionOnly,
                    _ => return Err(LoadError::new(line, "invalid SecRuleEngine mode")),
                });
            }
            Statement::Rule {
                variable,
                operator,
                actions,
                actions_omitted,
                terminal_action_eof,
                terminal_physical_ending,
                terminal_action_padding,
                line,
                source_path,
            } => {
                let raw_variable = variable.trim();
                // Native 3.0.17's whole-rule loader rejects the observed
                // unquoted pipe-bearing slash selector in ARGS_GET. Keep the
                // standalone target-list grammar and quoted selectors
                // expressive; this is a loader-boundary compatibility rule.
                let native_query_alternation =
                    crate::target_list::parse(raw_variable).is_ok_and(|targets| {
                        targets.iter().any(|target| {
                            let family = target.variable.trim_start_matches('&');
                            family.eq_ignore_ascii_case("ARGS_GET")
                                && target.selector.is_some_and(|selector| {
                                    !selector.starts_with(['\'', '"'])
                                        && selector.starts_with('/')
                                        && selector.ends_with('/')
                                        && selector.contains('|')
                                })
                        })
                    });
                if native_query_alternation {
                    return Err(LoadError::new(
                        line,
                        "invalid unquoted query selector alternation",
                    ));
                }
                let variable_name = raw_variable.strip_prefix('&').unwrap_or(raw_variable);
                if variable_name
                    .split_once(':')
                    .is_some_and(|(family, selector)| {
                        family.eq_ignore_ascii_case("MULTIPART_PART_HEADERS")
                            && selector.trim().is_empty()
                    })
                {
                    return Err(LoadError::new(line, "empty multipart header selector"));
                }
                let parent = continuation.take();
                let actionless = actions.trim().is_empty();
                omitted_terminal_chain_link = (parent.is_some() && actions_omitted).then_some(line);
                let mut terminal_message = None;
                let mut terminal_tag = None;
                let parsed_actions = if actionless {
                    Vec::new()
                } else {
                    match crate::action_list::parse(&actions) {
                        Ok(parsed) => parsed,
                        Err(cause) if terminal_action_eof => {
                            match crate::action_list::parse_terminal_message(
                                &actions,
                                &terminal_physical_ending,
                            )
                            .map_err(|cause| LoadError::action_list(line, &actions, cause))?
                            {
                                Some((parsed, message)) => {
                                    terminal_message = Some(message);
                                    parsed
                                }
                                None => match crate::action_list::parse_terminal_tag(
                                    &actions,
                                    &terminal_action_padding,
                                    &terminal_physical_ending,
                                )
                                .map_err(|cause| LoadError::action_list(line, &actions, cause))?
                                {
                                    Some((parsed, tag)) => {
                                        terminal_tag = Some(tag);
                                        parsed
                                    }
                                    None => {
                                        return Err(LoadError::action_list(line, &actions, cause));
                                    }
                                },
                            }
                        }
                        Err(cause) => return Err(LoadError::action_list(line, &actions, cause)),
                    }
                };
                let requested_phase = parsed_actions
                    .iter()
                    .find(|a| a.name == "phase")
                    .and_then(|a| a.argument)
                    .and_then(|v| crate::defaults::Phase::parse(v.trim_matches(['\'', '"'])))
                    .map(|phase| phase as u8);
                // Keep the engine's existing default-action selection for
                // non-log semantics. Logging itself follows the rule's
                // effective phase: implicit rules use phase 1; explicit or
                // chained rules use their declared/parent phase.
                let effective_log_phase = requested_phase
                    .or_else(|| parent.map(|(_, parent_phase)| parent_phase))
                    .or(Some(1));
                let effective_phase = phase_defaults
                    .iter()
                    .rev()
                    .position(Option::is_some)
                    .map(|offset| (5 - offset) as u8);
                let inherited_default = effective_phase
                    .and_then(|phase| phase_defaults[phase as usize - 1].as_ref())
                    .or_else(|| phase_defaults[0].as_ref())
                    .or_else(|| {
                        (requested_phase.is_none() && parent.is_none())
                            .then(|| future_phase_defaults[0].as_ref())
                            .flatten()
                    })
                    // Native ruleset loading accepts an ordinary rule before
                    // a later phase default. Its non-transform actions are
                    // retained for the rule just like a preceding default;
                    // transforms remain selected only from the rule's actual
                    // phase below (implicit rules still execute in phase 1).
                    .or_else(|| {
                        (requested_phase.is_none() && parent.is_none())
                            .then(|| future_phase_defaults.iter().rev().find_map(Option::as_ref))
                            .flatten()
                    });
                let effective_log_default = effective_log_phase
                    .and_then(|phase| phase_defaults[phase as usize - 1].as_ref())
                    .or_else(|| {
                        effective_log_phase
                            .and_then(|phase| future_phase_defaults[phase as usize - 1].as_ref())
                    })
                    .or_else(|| phase_defaults[0].as_ref())
                    .or_else(|| future_phase_defaults[0].as_ref());
                // Rule scheduling defaults to phase 1 even when a later
                // SecDefaultAction exists. Its non-transform metadata has
                // historically been selected from the latest declared
                // default, but transformations belong to the rule's actual
                // phase slot (unless phase is explicit or inherited by chain).
                let transform_phase = requested_phase
                    .or_else(|| parent.map(|(_, parent_phase)| parent_phase))
                    .unwrap_or(1);
                let transform_default = phase_defaults
                    .get(transform_phase.saturating_sub(1) as usize)
                    .and_then(Option::as_ref);
                let inherited = inherited_default
                    .map(|d| {
                        crate::defaults::inherit(&d.0, actions.trim_matches('"'))
                            .map_err(|e| LoadError::new(line, e.to_string()))
                    })
                    .transpose()?;
                // This native scalar has no keyed or regex selector grammar.
                // Reject malformed scalar selection as syntax, not a missing
                // variable capability, before collection lowering.
                if crate::target_list::parse(&variable).is_ok_and(|targets| {
                    targets.iter().any(|target| {
                        let name = target.variable.trim_start_matches('&');
                        (name.eq_ignore_ascii_case("URLENCODED_ERROR") && target.selector.is_some())
                            || name.split_once('.').is_some_and(|(family, _)| {
                                family.eq_ignore_ascii_case("URLENCODED_ERROR")
                            })
                    })
                }) {
                    return Err(LoadError::new(
                        line,
                        "URLENCODED_ERROR does not accept a selector",
                    ));
                }
                let tx_count = variable
                    .strip_prefix("&TX:")
                    .or_else(|| variable.strip_prefix("&tx:"));
                // Preserve keyed selectors for the shared resolver, including multipart headers.
                let request_count = variable.strip_prefix('&').filter(|selector| {
                    let family = if let Some(family) = argument_count_family(selector) {
                        family
                    } else {
                        selector
                            .split_once(':')
                            .or_else(|| selector.split_once('.'))
                            .map_or(*selector, |(family, _)| family)
                    };
                    [
                        "ARGS",
                        "ARGS_NAMES",
                        "ARGS_GET",
                        "ARGS_GET_NAMES",
                        "ARGS_POST",
                        "ARGS_POST_NAMES",
                        "MSC_PCRE_ERROR",
                        "MSC_PCRE_LIMITS_EXCEEDED",
                        "INBOUND_DATA_ERROR",
                        "OUTBOUND_DATA_ERROR",
                        "REQBODY_ERROR",
                        "URLENCODED_ERROR",
                        "REQBODY_PROCESSOR",
                        "REQBODY_PROCESSOR_ERROR",
                        "REQBODY_ERROR_MSG",
                        "REQBODY_PROCESSOR_ERROR_MSG",
                        "REQUEST_HEADERS",
                        "RESPONSE_HEADERS",
                        "REQUEST_HEADERS_NAMES",
                        "RESPONSE_HEADERS_NAMES",
                        "RESPONSE_CONTENT_TYPE",
                        "REQUEST_COOKIES",
                        "MULTIPART_PART_HEADERS",
                        "MULTIPART_NAME",
                        "MULTIPART_FILENAME",
                        "MULTIPART_FILENAME_CHARSET",
                        "MULTIPART_FILENAME_LANGUAGE",
                        "FILES",
                        "FILES_NAMES",
                        "FILES_SIZES",
                        "FILES_COMBINED_SIZE",
                        "IP",
                        "GLOBAL",
                        "SESSION",
                        "RESOURCE",
                        "REQUEST_METHOD",
                        "MODSEC_BUILD",
                        "REQUEST_PROTOCOL",
                        "REQUEST_URI",
                        "REQUEST_URI_RAW",
                        "QUERY_STRING",
                    ]
                    .iter()
                    .any(|supported| family.eq_ignore_ascii_case(supported))
                        || variables.get(family).is_some()
                        || ["RULE:msg", "RULE:rev", "RULE:severity", "RULE:logdata"]
                            .iter()
                            .any(|name| selector.eq_ignore_ascii_case(name))
                });
                if let Some(selector) = variable.strip_prefix('&')
                    && [
                        "REQUEST_METHOD",
                        "MODSEC_BUILD",
                        "REQUEST_PROTOCOL",
                        "REQUEST_URI",
                        "REQUEST_URI_RAW",
                        "QUERY_STRING",
                    ]
                    .iter()
                    .any(|scalar| {
                        selector
                            .split_once(':')
                            .or_else(|| selector.split_once('.'))
                            .is_some_and(|(family, _)| family.eq_ignore_ascii_case(scalar))
                    })
                {
                    return Err(LoadError::unsupported(
                        line,
                        "scalar request counts do not accept keys",
                    ));
                }
                if let Some(selector) = variable.strip_prefix('&')
                    && selector
                        .split_once(':')
                        .or_else(|| selector.split_once('.'))
                        .is_some_and(|(family, _)| {
                            family.eq_ignore_ascii_case("RESPONSE_CONTENT_TYPE")
                        })
                    && !selector.eq_ignore_ascii_case("RESPONSE_CONTENT_TYPE")
                {
                    return Err(LoadError::unsupported(
                        line,
                        "typed RESPONSE_CONTENT_TYPE count selectors are unsupported",
                    ));
                }
                // SecRule's simple TX target accepts both public spellings.
                // Normalize only this selector boundary; setvar expressions
                // retain their distinct literal/dynamic parsing semantics.
                let tx_value = variable
                    .get(..3)
                    .filter(|prefix| {
                        prefix.eq_ignore_ascii_case("TX:") || prefix.eq_ignore_ascii_case("TX.")
                    })
                    .map(|_| &variable[3..]);
                let ip_value = variable
                    .strip_prefix("IP:")
                    .or_else(|| variable.strip_prefix("ip:"));
                let resource_value = variable.strip_prefix("RESOURCE:");
                // Reuse the generated target grammar so alternation inside a
                // slash selector is not mistaken for a target separator. Lower
                // ordered whole/pattern/literal TX and literal query projections,
                // keeping standalone scalar TX lowering unchanged.
                let tx_targets = crate::target_list::parse(&variable).ok();
                let tx_pattern_targets = tx_targets.as_ref().filter(|targets| {
                    (targets.len() > 1
                        || targets.iter().any(|target| {
                            target.variable.eq_ignore_ascii_case("TX")
                                && target.selector.is_none()
                                && !target.excluded
                        })
                        || targets.iter().any(|target| {
                            target
                                .selector
                                .is_some_and(|selector| selector.starts_with('/'))
                        }))
                        && targets.iter().all(|target| {
                            if target.variable.eq_ignore_ascii_case("TX") {
                                match target.selector {
                                    None => !target.excluded,
                                    Some(selector)
                                        if target.excluded || !selector.starts_with('/') =>
                                    {
                                        crate::state::TxReference::parse_rule(&format!(
                                            "TX:{}",
                                            selector.trim_matches(['\'', '"'])
                                        ))
                                        .is_ok()
                                    }
                                    Some(selector) => {
                                        // Opening and closing delimiters must be distinct.
                                        selector.len() >= 2
                                            && selector.ends_with('/')
                                            // Native compound syntax does not own interior pipes.
                                            && (targets.len() == 1 || !selector.contains('|'))
                                    }
                                }
                            } else if target.variable.eq_ignore_ascii_case("ARGS_GET") {
                                target.selector.is_some_and(|key| {
                                    !key.is_empty()
                                        && key
                                            .bytes()
                                            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                                })
                            } else {
                                target.excluded
                                    && target.variable.eq_ignore_ascii_case("REQUEST_METHOD")
                                    && target.selector.is_none()
                            }
                        })
                        && targets.iter().any(|target| !target.excluded)
                        && targets
                            .iter()
                            .any(|target| target.variable.eq_ignore_ascii_case("TX"))
                });
                let tx_regex = tx_pattern_targets.and_then(|targets| {
                    targets
                        .iter()
                        .find(|target| {
                            !target.excluded
                                && target.variable.eq_ignore_ascii_case("TX")
                                && target
                                    .selector
                                    .is_some_and(|selector| selector.starts_with('/'))
                        })
                        .and_then(|target| target.selector)
                        .and_then(|selector| selector.strip_prefix('/')?.strip_suffix('/'))
                });
                let tx_exclusions = tx_pattern_targets.map_or_else(Vec::new, |targets| {
                    targets
                        .iter()
                        .filter(|target| {
                            target.excluded && target.variable.eq_ignore_ascii_case("TX")
                        })
                        .filter_map(|target| target.selector)
                        .map(|selector| {
                            if let Some(pattern) = selector
                                .strip_prefix('/')
                                .and_then(|body| body.strip_suffix('/'))
                            {
                                crate::TxExclusion::Pattern(
                                    crate::regex::Regex::new_with_match_limit(
                                        &format!("(?i){pattern}"),
                                        pcre_match_limit,
                                    )
                                    .map_err(|error| error.to_string()),
                                )
                            } else {
                                // Preserve native quote bytes in literal TX exclusions.
                                crate::TxExclusion::Literal(selector.to_owned())
                            }
                        })
                        .collect()
                });
                // ModSecurity's quoted SecRule operand is an implicit @rx pattern
                // unless it names an explicit operator. Keep explicit operator
                // parsing unchanged, and lower shorthand to the same safe matcher.
                let operand = operator.as_str();
                let (operator, negated) = operand
                    .strip_prefix('!')
                    .map_or((operand, false), |s| (s, true));
                let (name, parameter) = if operator.starts_with('@') {
                    operator.split_once(' ').unwrap_or((operator, ""))
                } else {
                    // An implicit operand is the whole pattern, including
                    // whitespace; only explicit operators split name/argument.
                    ("@rx", operator)
                };
                // v3.0.17's public scanner does not register noMatch: that
                // spelling is an implicit Rx pattern. Keep this exception
                // narrow; other unsupported operators retain their load error.
                // The parameterless unconditionalMatch scanner token requires
                // the closing quote after optional spaces. With a real tail,
                // the whole operand instead falls back to an implicit Rx.
                let (name, parameter) = if name.eq_ignore_ascii_case("@noMatch")
                    || (name.eq_ignore_ascii_case("@unconditionalMatch")
                        && !parameter.trim_matches(' ').is_empty())
                {
                    ("@rx", operator)
                } else {
                    (name, parameter)
                };
                // v3.0.17 GeoLookup inherits the default successful init and
                // ignores the operand; lookup uses only the selected value.
                if name.eq_ignore_ascii_case("@streq") && parameter.is_empty() {
                    return Err(LoadError::new(
                        line,
                        "@streq requires a non-empty parameter",
                    ));
                }
                // The v3.0.17 built-in operator scanner compares names
                // without case sensitivity. Canonicalize only recognized
                // built-ins; custom operator names retain their exact spelling.
                let name = canonical_builtin_operator_name(name).unwrap_or(name);
                let phrase_matcher = if matches!(name, "@pm") {
                    Some(
                        crate::phrase::PhraseMatcher::compile(parameter)
                            .map_err(|_| LoadError::new(line, "invalid phrase operand"))?,
                    )
                } else if matches!(name, "@pmFromFile" | "@pmf") {
                    let path = parameter.trim_matches(['\'', '\"']);
                    let source = source_path.as_deref().ok_or_else(|| {
                        LoadError::new(line, "@pmFromFile requires a local rule source")
                    })?;
                    let (matcher, receipt) =
                        crate::phrase::PhraseMatcher::from_file_relative_to_with_receipt(
                            path, source,
                        )
                        .map_err(|_| LoadError::new(line, "cannot load phrase file"))?;
                    if let Some(receipts) = phrase_receipts.as_deref_mut() {
                        receipts.push(receipt);
                    }
                    Some(matcher)
                } else {
                    None
                };
                let word_operator = name.eq_ignore_ascii_case("@containsWord");
                let strmatch_operator = name.eq_ignore_ascii_case("@strmatch");
                let operator = match name {
                    "@unconditionalMatch" => MethodOperator::UnconditionalMatch,
                    "@noMatch" => MethodOperator::NoMatch,
                    "@geoLookup" => MethodOperator::GeoLookup,
                    "@pm" => MethodOperator::Phrase(
                        phrase_matcher
                            .ok_or_else(|| LoadError::new(line, "invalid phrase operand"))?,
                    ),
                    "@pmFromFile" | "@pmf" => MethodOperator::Phrase(
                        phrase_matcher
                            .ok_or_else(|| LoadError::new(line, "invalid phrase file"))?,
                    ),
                    "@verifyCC" if parameter.is_empty() => {
                        return Err(LoadError::new(line, "verifyCC requires a regex operand"));
                    }
                    "@verifyCC" => MethodOperator::Regex {
                        regex: crate::regex::Regex::new_verify_cc(parameter)
                            .map_err(|_| LoadError::new(line, "invalid verifyCC regex pattern"))?,
                        global: false,
                        negated,
                    },
                    "@verifySSN" | "@verifyCPF" | "@verifySVNR" => {
                        if parameter.is_empty() {
                            return Err(LoadError::new(
                                line,
                                "verification requires a regex operand",
                            ));
                        }
                        let kind = match name {
                            "@verifySSN" => crate::regex::Verification::Ssn,
                            "@verifyCPF" => crate::regex::Verification::Cpf,
                            _ => crate::regex::Verification::Svnr,
                        };
                        MethodOperator::Regex {
                            regex: crate::regex::Regex::new_verification(parameter, kind),
                            global: false,
                            negated,
                        }
                    }
                    "@rx" | "@rxGlobal" => MethodOperator::Regex {
                        regex: crate::regex::Regex::new_with_match_limit(
                            parameter,
                            pcre_match_limit,
                        )
                        .map_err(|_| LoadError::new(line, "invalid regex pattern"))?,
                        global: name == "@rxGlobal",
                        negated,
                    },
                    "@streq" => MethodOperator::String(StringOperator::Streq),
                    "@validateByteRange" => MethodOperator::ValidateByteRange(
                        crate::validation::ByteRange::parse(parameter.as_bytes())
                            .map_err(|e| LoadError::with_byte_range(line, e))?,
                    ),
                    "@validateUrlEncoding" => MethodOperator::ValidateUrlEncoding,
                    "@validateUtf8Encoding" => MethodOperator::ValidateUtf8Encoding,
                    "@ipMatch" => MethodOperator::IpMatch(
                        crate::operators::IpMatch::parse(parameter)
                            .map_err(|e| LoadError::new(line, e.to_string()))?,
                    ),
                    "@detectSQLi" => MethodOperator::DetectSqli,
                    "@detectXSS" => MethodOperator::DetectXss,
                    "@ipMatchFromFile" | "@ipMatchF" | "@ipmFromFile" | "@ipmF" => {
                        let source = source_path.as_deref().ok_or_else(|| {
                            LoadError::new(line, "@ipMatchFromFile requires a local rule source")
                        })?;
                        let file = parameter.trim_matches(['\'', '\"']);
                        let path = source
                            .parent()
                            .unwrap_or_else(|| std::path::Path::new("."))
                            .join(file);
                        let contents = std::fs::read_to_string(&path).map_err(|error| {
                            LoadError::new(
                                line,
                                format!("cannot read IP list {}: {error}", path.display()),
                            )
                        })?;
                        MethodOperator::IpMatch(
                            crate::operators::IpMatch::parse(&contents)
                                .map_err(|e| LoadError::new(line, e.to_string()))?,
                        )
                    }
                    "@contains" => MethodOperator::String(StringOperator::Contains),
                    _ if word_operator => MethodOperator::String(StringOperator::ContainsWord),
                    _ if strmatch_operator => MethodOperator::String(StringOperator::Strmatch),
                    "@beginsWith" => MethodOperator::String(StringOperator::BeginsWith),
                    "@endsWith" => MethodOperator::String(StringOperator::EndsWith),
                    "@within" => MethodOperator::String(StringOperator::Within),
                    "@eq" => MethodOperator::Numeric(NumericOperator::Eq),
                    "@gt" => MethodOperator::Numeric(NumericOperator::Gt),
                    "@ge" => MethodOperator::Numeric(NumericOperator::Ge),
                    "@lt" => MethodOperator::Numeric(NumericOperator::Lt),
                    "@le" => MethodOperator::Numeric(NumericOperator::Le),
                    _ if name.starts_with('@') => operators
                        .get(&name[1..])
                        .map(MethodOperator::Custom)
                        .ok_or_else(|| LoadError::unsupported(line, "unsupported operator"))?,
                    _ => return Err(LoadError::unsupported(line, "unsupported operator")),
                };
                let parsed = parsed_actions;
                let (
                    mut id,
                    mut status,
                    mut phase,
                    mut deny,
                    mut pass,
                    mut block,
                    mut skip,
                    mut skip_after,
                ) = (None, None, None, false, false, false, None, None);
                let mut allow_scope = None;
                let mut redirect_path: Option<String> = None;
                let (mut log, mut message, mut logdata) = (true, None, None);
                let mut explicit_log = false;
                let mut delivery_log_override = None;
                let mut chain = false;
                let mut audit_logging = None;
                let (mut tags, mut version, mut revision, mut severity) =
                    (Vec::new(), None, None, None);
                let (mut accuracy, mut maturity) = (None, None);
                let mut accuracy_was_quoted = None;
                let mut unquoted_metadata_first_was_accuracy = None;
                let mut compiled_actions = Vec::new();
                let mut xml_namespaces = std::collections::BTreeMap::new();
                let selected_transforms = transform_default
                    .map(|default| default.0.transformations.as_slice())
                    .or_else(|| {
                        future_phase_defaults[transform_phase as usize - 1]
                            .as_ref()
                            .map(|default| default.0.transformations.as_slice())
                    });
                let prepared_future_transforms = selected_transforms
                    .into_iter()
                    .flat_map(|names| names.iter())
                    .map(|name| {
                        crate::transformations::prepare(name, transformation_registry)
                            .map_err(|message| LoadError::new(line, message))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                // `inherited` already merges explicit rule transformations for
                // action semantics. Seed the executable plan from raw defaults
                // only; the ordered action loop below appends explicit `t:`
                // actions (and applies positional `t:none`) exactly once.
                let mut transformations = prepared_future_transforms;
                let mut multi_match = false;
                for entry in parsed {
                    let action = entry.name;
                    let raw_value = entry.argument;
                    if action.eq_ignore_ascii_case("chain") {
                        chain = true;
                        continue;
                    }
                    let value = entry.argument.map(strip_matching_action_quotes);
                    if action.eq_ignore_ascii_case("id") {
                        let v = value.unwrap_or("");
                        id = Some(
                            v.parse::<crate::RuleId>()
                                .map_err(|cause| LoadError::invalid_rule_id(line, cause))?,
                        );
                    } else if action == "status" {
                        let v = value.unwrap_or("");
                        status = Some(
                            v.parse::<u16>()
                                .map_err(|_| LoadError::new(line, "invalid status"))?,
                        );
                    } else if action.eq_ignore_ascii_case("redirect") {
                        let destination = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "redirect requires a non-empty destination")
                        })?;
                        validate_retained_text(destination, line, variables, true)?;
                        redirect_path = Some(destination.to_owned());
                        allow_scope = None;
                        deny = false;
                        pass = false;
                    } else if action.eq_ignore_ascii_case("phase") {
                        let v = value.unwrap_or("");
                        phase = Some(
                            crate::defaults::Phase::parse(v)
                                .map(|p| p as u8)
                                .ok_or_else(|| LoadError::new(line, "invalid phase"))?,
                        );
                    } else if action == "allow" {
                        allow_scope = Some(crate::AllowScope::parse(value).ok_or_else(|| {
                            LoadError::new(line, "allow accepts only phase or request")
                        })?);
                        deny = false;
                        pass = false;
                        redirect_path = None;
                    } else if action.eq_ignore_ascii_case("deny")
                        || action.eq_ignore_ascii_case("drop")
                    {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "deny and drop take no argument"));
                        }
                        deny = true;
                        pass = false;
                        redirect_path = None;
                        allow_scope = None;
                    } else if action == "block" {
                        block = true;
                    } else if action == "pass" {
                        pass = true;
                        deny = false;
                        redirect_path = None;
                        allow_scope = None;
                    } else if action == "skip" {
                        let raw = raw_value.unwrap_or("");
                        if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
                            return Err(LoadError::new(line, "invalid skip argument"));
                        }
                        let count = raw
                            .parse::<usize>()
                            .map_err(|_| LoadError::new(line, "invalid skip argument"))?;
                        skip = Some(count);
                    } else if action == "skipAfter" {
                        let marker = value.unwrap_or("");
                        if marker.is_empty() {
                            return Err(LoadError::new(line, "invalid skipAfter marker"));
                        }
                        skip_after = Some(marker.to_owned());
                    } else if action.eq_ignore_ascii_case("log") {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "log takes no argument"));
                        }
                        log = true;
                        delivery_log_override = Some(true);
                        explicit_log = true;
                    } else if action.eq_ignore_ascii_case("nolog") {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "nolog takes no argument"));
                        }
                        log = false;
                        delivery_log_override = Some(false);
                        explicit_log = true;
                    } else if action == "auditlog" {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "auditlog takes no argument"));
                        }
                        delivery_log_override = Some(true);
                        audit_logging = Some(true);
                    } else if action == "noauditlog" {
                        if raw_value.is_some() {
                            return Err(LoadError::new(line, "noauditlog takes no argument"));
                        }
                        delivery_log_override = Some(false);
                        audit_logging = Some(false);
                    } else if action.eq_ignore_ascii_case("msg") {
                        if value == Some("") {
                            return Err(LoadError::new(line, "msg requires a non-empty value"));
                        }
                        if let Some(text) = value {
                            validate_retained_text(text, line, variables, true)?;
                        }
                        message = raw_value
                            .map(strip_matching_action_quotes)
                            .map(str::to_owned);
                    } else if action.eq_ignore_ascii_case("logdata") {
                        if value == Some("") {
                            return Err(LoadError::new(line, "logdata requires a non-empty value"));
                        }
                        if let Some(text) = value {
                            validate_retained_text(text, line, variables, true)?;
                        }
                        logdata = value.map(str::to_owned);
                    } else if action.eq_ignore_ascii_case("t") {
                        if entry.argument_has_leading_whitespace {
                            return Err(LoadError::new(
                                line,
                                "transformation name cannot have whitespace after `t:`",
                            ));
                        }
                        match value.unwrap_or("") {
                            t if t.eq_ignore_ascii_case("none") => transformations.clear(),
                            t => transformations.push(
                                crate::transformations::prepare(t, transformation_registry)
                                    .map_err(|message| LoadError::new(line, message))?,
                            ),
                        }
                    } else if action.eq_ignore_ascii_case("multiMatch") {
                        if value.is_some() {
                            return Err(LoadError::new(line, "multiMatch takes no argument"));
                        }
                        multi_match = true;
                    } else if action.eq_ignore_ascii_case("xmlns") {
                        let raw = raw_value
                            .ok_or_else(|| LoadError::new(line, "xmlns requires prefix=URI"))?;
                        let (prefix, uri) = raw.split_once('=').ok_or_else(|| {
                            LoadError::new(line, "xmlns format requires prefix=URI")
                        })?;
                        let prefix = prefix.trim();
                        let uri = strip_matching_action_quotes(uri.trim());
                        if prefix.is_empty() || uri.is_empty() || !uri.starts_with("http://") {
                            return Err(LoadError::new(
                                line,
                                "xmlns requires non-empty prefix and http:// URI",
                            ));
                        }
                        xml_namespaces.insert(prefix.to_owned(), uri.to_owned());
                    } else if action.eq_ignore_ascii_case("tag") {
                        let tag = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "tag requires a non-empty value")
                        })?;
                        validate_retained_text(tag, line, variables, false)?;
                        tags.push(tag.to_owned());
                    } else if action.eq_ignore_ascii_case("ver") {
                        let ver = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "ver requires a non-empty value")
                        })?;
                        version = Some(ver.to_owned());
                    } else if action.eq_ignore_ascii_case("rev") {
                        let rev = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, "rev requires a non-empty value")
                        })?;
                        revision = Some(rev.to_owned());
                    } else if action.eq_ignore_ascii_case("severity") {
                        let v = value
                            .filter(|v| !v.is_empty())
                            .ok_or_else(|| LoadError::new(line, "severity requires a value"))?;
                        severity = Some(parse_severity(v, line)?);
                    } else if action.eq_ignore_ascii_case("accuracy")
                        || action.eq_ignore_ascii_case("maturity")
                    {
                        let v = value.filter(|v| !v.is_empty()).ok_or_else(|| {
                            LoadError::new(line, format!("{action} requires a value"))
                        })?;
                        let parsed = parse_stoi_prefix(v)
                            .ok_or_else(|| LoadError::new(line, format!("invalid {action}")))?;
                        // The first bare numeric token owns the remaining
                        // source text. It updates its own field, independently
                        // of preceding quoted metadata (including that field).
                        // Later bare entries are operand text, not actions.
                        let quoted = entry.argument.is_some_and(|raw| {
                            raw.starts_with(['\'', '"']) && raw.ends_with(['\'', '"'])
                        });
                        if action.eq_ignore_ascii_case("accuracy") {
                            accuracy_was_quoted.get_or_insert(quoted);
                        } else if quoted && accuracy_was_quoted == Some(false) {
                            return Err(LoadError::new(
                                line,
                                "quoted maturity following unquoted accuracy is invalid",
                            ));
                        }
                        if quoted {
                            if action.eq_ignore_ascii_case("accuracy") {
                                accuracy.get_or_insert(parsed);
                            } else {
                                maturity.get_or_insert(parsed);
                            }
                        } else if unquoted_metadata_first_was_accuracy.is_none() {
                            let first_is_accuracy = action.eq_ignore_ascii_case("accuracy");
                            unquoted_metadata_first_was_accuracy = Some(first_is_accuracy);
                            if first_is_accuracy {
                                accuracy = Some(parsed);
                            } else {
                                maturity = Some(parsed);
                            }
                        } else if unquoted_metadata_first_was_accuracy == Some(false) {
                            // Later bare metadata actions do not reset the
                            // field initialized by the first bare action.
                        }
                    } else if action.eq_ignore_ascii_case("ctl") {
                        let Some(control) = value else {
                            return Err(LoadError::new(line, "malformed ctl action"));
                        };
                        // The released lexer permits separator whitespace before a
                        // comma, but not a terminal whitespace token after this ctl.
                        if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("ruleEngine"))
                            && !actions[entry.span.end..].is_empty()
                            && actions[entry.span.end..].trim().is_empty()
                        {
                            return Err(LoadError::new(
                                line,
                                "invalid terminal ctl ruleEngine whitespace",
                            ));
                        }
                        if let Some((ids, ranges)) = ctl_remove_ids(control) {
                            compiled_actions.push(RuleAction::RemoveById { ids, ranges });
                        } else if let Some((id, target)) = ctl_remove_target_by_id(control) {
                            compiled_actions.push(RuleAction::RemoveTargetById { id, target });
                        } else if let Some((tag, target)) = ctl_remove_target_by_tag(control) {
                            compiled_actions.push(RuleAction::RemoveTargetByTag { tag, target });
                        } else if let Some(tag) = ctl_remove_tag(control) {
                            compiled_actions.push(RuleAction::RemoveByTag {
                                tag: tag.to_owned(),
                            });
                        } else if let Some(access) = ctl_request_body_access(control) {
                            compiled_actions.push(access);
                        } else if let Some(processor) = ctl_request_body_processor(control) {
                            compiled_actions.push(processor);
                        } else if let Some(force) = ctl_force_request_body_variable(control) {
                            compiled_actions.push(force);
                        } else if let Some(policy) = ctl_audit_engine(control) {
                            // Native initializes an Off writer when a loaded control can
                            // enable auditing, even if its rule never executes.
                            audit_control_active |= !matches!(
                                policy,
                                RuleAction::SetAuditEngine(crate::AuditEngineMode::Off)
                            );
                            compiled_actions.push(policy);
                        } else if let Some(mode) = ctl_rule_engine(control) {
                            compiled_actions.push(mode);
                        } else if let Some(parts) = ctl_audit_log_parts(control) {
                            compiled_actions.push(parts);
                        } else if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("auditEngine"))
                        {
                            return Err(LoadError::new(line, "invalid ctl auditEngine value"));
                        } else if control
                            .split_once('=')
                            .is_some_and(|(name, _)| name.eq_ignore_ascii_case("ruleEngine"))
                        {
                            return Err(LoadError::new(line, "invalid ctl ruleEngine value"));
                        } else if control.split_once('=').is_some_and(|(name, _)| {
                            name.eq_ignore_ascii_case("requestBodyProcessor")
                        }) {
                            return Err(LoadError::unsupported(
                                line,
                                "unsupported request body processor",
                            ));
                        } else if control.split_once('=').is_some_and(|(name, _)| {
                            name.eq_ignore_ascii_case("forceRequestBodyVariable")
                        }) {
                            return Err(LoadError::new(
                                line,
                                "invalid forceRequestBodyVariable value",
                            ));
                        } else {
                            return Err(LoadError::new(
                                line,
                                "unsupported or malformed ctl action",
                            ));
                        }
                    } else if action.eq_ignore_ascii_case("setenv") {
                        let expression = value
                            .ok_or_else(|| LoadError::new(line, "setenv requires an operand"))?;
                        compiled_actions.push(RuleAction::SetEnv {
                            expression: expression.as_bytes().to_vec(),
                        });
                    } else if action.eq_ignore_ascii_case("setvar") {
                        let raw = raw_value.unwrap_or("");
                        let expression = if raw.starts_with('\'') && !raw.ends_with('\'') {
                            &raw[1..]
                        } else if raw.starts_with(['\'', '"']) {
                            strip_setvar_quotes(raw, line)?
                        } else {
                            raw
                        };
                        if setvar_has_empty_rhs(&format!("setvar:{expression}")) {
                            return Err(LoadError::new(line, "empty setvar assignment value"));
                        }
                        let normalized = format!("setvar:{expression}");
                        validate_global_assignment_rhs(expression, line, variables)?;
                        validate_assignment_macro_families(expression, line, variables)?;
                        if ordinary_tx_literal_has_extra_equals(&normalized) {
                            return Err(LoadError::new(
                                line,
                                "unquoted equals in ordinary TX setvar literal value",
                            ));
                        }
                        compiled_actions.push(RuleAction::SetVar {
                            expression: normalized.into_bytes(),
                        });
                    } else if action
                        .get(..9)
                        .is_some_and(|p| p.eq_ignore_ascii_case("expirevar"))
                    {
                        let expression = if action.eq_ignore_ascii_case("expirevar") {
                            value.unwrap_or("")
                        } else {
                            action.get(10..).unwrap_or("")
                        }
                        .trim_matches(['\'', '"']);
                        if expression.is_empty() {
                            return Err(LoadError::new(line, "invalid expirevar action"));
                        }
                        compiled_actions.push(RuleAction::ExpireVar {
                            expression: expression.as_bytes().to_vec(),
                        });
                    } else if action == "capture" {
                        compiled_actions.push(RuleAction::Capture);
                    } else if action == "initcol" {
                        let value = value.unwrap_or("");
                        if let Some(key) = value.strip_prefix("ip=") {
                            if key.is_empty() {
                                return Err(LoadError::new(
                                    line,
                                    "initcol IP key must be a nonempty value",
                                ));
                            }
                            compiled_actions.push(RuleAction::InitIp {
                                key: key.as_bytes().to_vec(),
                            });
                        } else if let Some(key) = value.strip_prefix("global=") {
                            if key.is_empty() {
                                return Err(LoadError::new(
                                    line,
                                    "initcol GLOBAL key must be nonempty",
                                ));
                            }
                            validate_global_initcol_macros(key, line)?;
                            compiled_actions.push(RuleAction::InitGlobal {
                                key: key.as_bytes().to_vec(),
                            });
                        } else if let Some(key) = value.strip_prefix("resource=") {
                            if key.is_empty() {
                                return Err(LoadError::new(
                                    line,
                                    "initcol RESOURCE key must be a nonempty literal",
                                ));
                            }
                            compiled_actions.push(RuleAction::InitResource {
                                key: key.as_bytes().to_vec(),
                            });
                        } else {
                            return Err(LoadError::new(
                                line,
                                "only initcol:ip=..., literal initcol:global=..., and literal initcol:resource=... are supported",
                            ));
                        }
                    } else if action == "setrsc" {
                        let key = value.unwrap_or("").trim_matches(['\'', '"']);
                        if key.is_empty() {
                            return Err(LoadError::new(
                                line,
                                "setrsc requires a nonempty resource key",
                            ));
                        }
                        compiled_actions.push(RuleAction::SetResourceKey {
                            key: key.as_bytes().to_vec(),
                        });
                    } else if action == "setuid" {
                        let id = value.unwrap_or("").trim_matches(['\'', '"']);
                        if id.is_empty() {
                            return Err(LoadError::new(line, "setuid requires a nonempty user id"));
                        }
                        compiled_actions.push(RuleAction::SetUserId {
                            id: id.as_bytes().to_vec(),
                        });
                    } else if action == "setsid" {
                        let id = value.unwrap_or("").trim_matches(['\'', '"']);
                        if id.is_empty() {
                            return Err(LoadError::new(
                                line,
                                "setsid requires a nonempty session id",
                            ));
                        }
                        compiled_actions.push(RuleAction::SetSessionId {
                            id: id.as_bytes().to_vec(),
                        });
                    } else {
                        if let Some(custom) = action_registry.get(entry.name) {
                            if let Some(value) = raw_value {
                                if !custom.supports_arguments() {
                                    return Err(LoadError::unsupported(
                                        line,
                                        format!(
                                            "action `{}` does not accept arguments",
                                            entry.name
                                        ),
                                    ));
                                }
                                let literal = value.trim_matches(['\'', '"']);
                                if literal.is_empty() {
                                    return Err(LoadError::new(
                                        line,
                                        format!(
                                            "action `{}` argument must not be empty",
                                            entry.name
                                        ),
                                    ));
                                }
                                if literal.contains('%') {
                                    return Err(LoadError::unsupported(
                                        line,
                                        "action arguments must be literal",
                                    ));
                                }
                                compiled_actions.push(RuleAction::Custom {
                                    action: custom,
                                    argument: Some(literal.to_owned()),
                                });
                            } else {
                                compiled_actions.push(RuleAction::Custom {
                                    action: custom,
                                    argument: None,
                                });
                            }
                        } else {
                            return Err(LoadError::unsupported(
                                line,
                                format!("unsupported action `{action}`"),
                            ));
                        }
                    }
                }
                if let Some(tag) = terminal_tag {
                    tags.push(tag);
                }
                let explicit_id = id.is_some();
                let id = match id {
                    Some(id) => id,
                    None if let Some((parent_id, _)) = parent => parent_id,
                    None if actionless => 0,
                    None => return Err(LoadError::new(line, "missing id")),
                };
                let phase = phase
                    .or_else(|| parent.map(|(_, parent_phase)| parent_phase))
                    .or_else(|| actionless.then_some(1))
                    .or(Some(1))
                    .ok_or_else(|| LoadError::new(line, "missing phase"))?;
                // SecDefaultAction's disruptive action is consumed by an
                // explicit rule-level block; it is not an implicit action
                // for every matching rule. Native v3.0.17 reports a match
                // without intervention when the rule has no disruptive
                // action, even when the default is deny.
                let effective_deny = deny
                    || (block
                        && inherited.as_ref().is_some_and(|d| {
                            d.disruptive == crate::defaults::DisruptiveAction::Deny
                        })
                        && !pass
                        && allow_scope.is_none()
                        && redirect_path.is_none());
                if parent.is_some()
                    && (deny || pass || block || allow_scope.is_some() || redirect_path.is_some())
                {
                    return Err(LoadError::new(
                        line,
                        "disruptive action is not allowed on a chain continuation",
                    ));
                }
                // Native ordinary rules need a valid identifier, not an explicit
                // processing action. Metadata-only (including id-only) rules
                // use the same implicit phase and logging defaults as other rules.
                if !(1..=5).contains(&phase) || (parent.is_none() && actionless && !explicit_id) {
                    return Err(LoadError::new(
                        line,
                        "rule requires phase:1 and pass or deny",
                    ));
                }
                if id == 0 {
                    return Err(LoadError::new(line, "id must be nonzero"));
                }
                if explicit_id && !ids.insert(id) {
                    return Err(LoadError::new(line, "duplicate rule id"));
                }
                if parent.is_none() && explicit_id {
                    declaration_lines.insert(id, line);
                }
                if chain {
                    continuation = Some((id, phase));
                }
                if let Some(status) = status {
                    source_statuses.insert(rules.len(), status);
                    if parent.is_none() {
                        declared_statuses.insert(id, status);
                    }
                }
                let status = if redirect_path.is_some() {
                    match status {
                        // v3.0.17's redirect action selects only this status
                        // range; other explicit values fall back to 302.
                        Some(301..=307) => status.unwrap_or(302),
                        Some(_) => 302,
                        None => inherited
                            .as_ref()
                            .map(|d| d.status)
                            .filter(|value| (301..=307).contains(value))
                            .unwrap_or(302),
                    }
                } else {
                    status
                        .or_else(|| inherited.as_ref().map(|d| d.status))
                        .unwrap_or(403)
                };
                if let Some(default) = effective_log_default
                    && !explicit_log
                {
                    log = default.0.log;
                }
                if !(100..=599).contains(&status) {
                    return Err(LoadError::new(line, "status must be between 100 and 599"));
                }
                let condition = if let Some(family) = request_count {
                    if family.is_empty() {
                        return Err(LoadError::new(line, "empty request collection selector"));
                    }
                    // IP counts use the bound persistent namespace rather than
                    // RequestVariables. Preserve literal member spelling for
                    // MATCHED_VAR_NAME; lookup itself is case-insensitive.
                    let ip_count = family
                        .split([':', '.'])
                        .next()
                        .is_some_and(|name| name.eq_ignore_ascii_case("IP"));
                    let ip_selector = if ip_count {
                        let member = family.split_once([':', '.']).map(|(_, member)| member);
                        if member.is_some_and(str::is_empty) {
                            return Err(LoadError::new(line, "empty IP count member"));
                        }
                        let regex_member = member.is_some_and(|name| {
                            name.starts_with('/') && name.ends_with('/') && name.len() >= 2
                        });
                        if (family.contains(['|', ',']) && !regex_member)
                            || member.is_some_and(|name| name.contains(['%', '{', '}']))
                            || (member.is_some_and(|name| name.contains('/')) && !regex_member)
                        {
                            return Err(LoadError::unsupported(
                                line,
                                "IP counts support a single literal member or bare collection only",
                            ));
                        }
                        Some(member.map_or_else(|| "IP".to_owned(), |name| format!("IP:{name}")))
                    } else {
                        None
                    };
                    let global_count = family
                        .split_once(':')
                        .or_else(|| family.split_once('.'))
                        .is_some_and(|(family, name)| {
                            family.eq_ignore_ascii_case("GLOBAL") && !name.is_empty()
                        });
                    let count_operator = match operator {
                        MethodOperator::UnconditionalMatch if global_count || ip_count => operator,
                        MethodOperator::GeoLookup => operator,
                        MethodOperator::Numeric(_) => operator,
                        MethodOperator::Custom(_) => operator,
                        MethodOperator::String(
                            crate::StringOperator::ContainsWord
                            | crate::StringOperator::Strmatch
                            | crate::StringOperator::Within
                            | crate::StringOperator::BeginsWith
                            | crate::StringOperator::EndsWith,
                        ) if family.starts_with("REQUEST_HEADERS") => operator,
                        MethodOperator::String(
                            crate::StringOperator::Streq | crate::StringOperator::Contains,
                        ) if family.starts_with("REQUEST_HEADERS")
                            || is_plain_string_count_family(family) =>
                        {
                            operator
                        }
                        MethodOperator::String(
                            crate::StringOperator::ContainsWord
                            | crate::StringOperator::Strmatch
                            | crate::StringOperator::Within
                            | crate::StringOperator::BeginsWith
                            | crate::StringOperator::EndsWith,
                        ) if is_plain_string_count_family(family) => operator,
                        // Count selectors produce decimal bytes, just like the
                        // already-supported header/TX counts. Ordinary regex
                        // admission does not depend on the collection family.
                        MethodOperator::Regex { global: false, .. } => operator,
                        _ => {
                            return Err(LoadError::new(
                                line,
                                "collection count supports numeric, ordinary string, and non-global regex operators",
                            ));
                        }
                    };
                    let count_selector = ip_selector.as_deref().unwrap_or_else(|| {
                        argument_count_family(variable.strip_prefix('&').unwrap_or(&variable))
                            .or_else(|| {
                                let raw = variable.strip_prefix('&').unwrap_or(&variable);
                                ["ARGS_GET", "ARGS_POST"]
                                    .iter()
                                    .any(|candidate| {
                                        raw.get(..candidate.len()).is_some_and(|prefix| {
                                            prefix.eq_ignore_ascii_case(candidate)
                                        }) && raw
                                            .as_bytes()
                                            .get(candidate.len())
                                            .is_some_and(|separator| *separator == b':')
                                    })
                                    .then_some(raw)
                            })
                            .unwrap_or(family)
                    });
                    RuleCondition::RequestCount {
                        selector: count_selector.to_owned(),
                        custom_provider: variables.get(family.split(':').next().unwrap_or("")),
                        operator: count_operator,
                        parameter: parameter.to_owned(),
                        negated,
                        transformations: transformations.clone(),
                    }
                } else if variable.starts_with('&')
                    && tx_count.is_none()
                    && !variable
                        .split([':', '|', ','])
                        .next()
                        .is_some_and(crate::geo_selector::is_geo)
                {
                    return Err(LoadError::unsupported(line, "unsupported count target"));
                } else if let Some(name) = ip_value {
                    let selector =
                        if name.starts_with('/') && name.ends_with('/') && name.len() >= 2 {
                            Some(
                                crate::regex::Regex::new(&name[1..name.len() - 1]).map_err(
                                    |_| LoadError::new(line, "invalid IP selector regex"),
                                )?,
                            )
                        } else {
                            if name.is_empty()
                                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                            {
                                return Err(LoadError::new(line, "invalid IP selector"));
                            }
                            None
                        };
                    RuleCondition::IpValue {
                        name: name.to_owned(),
                        selector,
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                } else if let Some(name) = resource_value {
                    if name.is_empty()
                        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    {
                        return Err(LoadError::new(line, "invalid RESOURCE selector"));
                    }
                    RuleCondition::ResourceValue {
                        name: name.to_owned(),
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                } else if let Some(name) = tx_count {
                    if !matches!(
                        operator,
                        MethodOperator::Numeric(_)
                            | MethodOperator::GeoLookup
                            | MethodOperator::String(
                                crate::StringOperator::Streq
                                    | crate::StringOperator::Contains
                                    | crate::StringOperator::ContainsWord
                                    | crate::StringOperator::Strmatch
                                    | crate::StringOperator::Within
                                    | crate::StringOperator::BeginsWith
                                    | crate::StringOperator::EndsWith,
                            )
                            | MethodOperator::Regex { global: false, .. }
                    ) {
                        return Err(LoadError::new(
                            line,
                            "TX count requires a numeric, string, or non-global regex operator",
                        ));
                    }
                    crate::state::TxReference::parse_rule(&format!("TX:{name}"))
                        .map_err(|_| LoadError::new(line, "invalid TX count variable"))?;
                    RuleCondition::TxCount {
                        name: name.to_owned(),
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                        transformations: transformations.clone(),
                    }
                } else if variable.eq_ignore_ascii_case("TX") || tx_pattern_targets.is_some() {
                    RuleCondition::TxSelected {
                        exclusions: tx_exclusions,
                        targets: tx_pattern_targets.map_or_else(Vec::new, |targets| {
                            targets
                                .iter()
                                .filter(|target| !target.excluded)
                                .filter_map(|target| {
                                    if target.variable.eq_ignore_ascii_case("TX") {
                                        let Some(selector) = target.selector else {
                                            return Some(crate::TxProjection::Whole);
                                        };
                                        Some(
                                            if let Some(pattern) = selector
                                                .strip_prefix('/')
                                                .and_then(|p| p.strip_suffix('/'))
                                            {
                                                crate::TxProjection::Pattern(
                                                    crate::regex::Regex::new_with_match_limit(
                                                        &format!("(?i){pattern}"),
                                                        pcre_match_limit,
                                                    )
                                                    .map_err(|error| error.to_string()),
                                                )
                                            } else {
                                                crate::TxProjection::Literal(
                                                    selector.trim_matches(['\'', '"']).to_owned(),
                                                )
                                            },
                                        )
                                    } else {
                                        let key = target.selector?;
                                        (!targets.iter().any(|excluded| {
                                            excluded.excluded
                                                && excluded
                                                    .variable
                                                    .eq_ignore_ascii_case(target.variable)
                                                && excluded.selector.is_some_and(|name| {
                                                    name.eq_ignore_ascii_case(key)
                                                })
                                        }))
                                        .then(|| {
                                            crate::TxProjection::Query(format!("ARGS_GET:{key}"))
                                        })
                                    }
                                })
                                .collect()
                        }),
                        regex: tx_regex.map(|pattern| {
                            // Native TX pattern selection is case-insensitive, while
                            // the selected metadata keeps the stored label spelling.
                            crate::regex::Regex::new_with_match_limit(
                                &format!("(?i){pattern}"),
                                pcre_match_limit,
                            )
                            .map_err(|error| error.to_string())
                        }),
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                } else if variable
                    .get(..3)
                    .is_some_and(|p| p.eq_ignore_ascii_case("TX:"))
                    && variable[3..].starts_with('/')
                {
                    return Err(LoadError::new(line, "invalid TX regex target"));
                } else if let Some(name) = tx_value {
                    crate::state::TxReference::parse_rule(&format!("TX:{name}"))
                        .map_err(|_| LoadError::new(line, "invalid TX variable"))?;
                    RuleCondition::TxValue {
                        name: name.to_owned(),
                        updated_targets: Vec::new(),
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                } else {
                    let targets = crate::target_list::parse(&variable)
                        .map_err(|_| LoadError::new(line, "invalid variable target list"))?;
                    let has_exclusions = targets.iter().any(|t| t.excluded);
                    // Header and named query/form selectors use the
                    // compiled matcher for slash-delimited member-name patterns.
                    let has_regex_selector = targets.iter().any(|target| {
                        if matches!(
                            target.variable.to_ascii_uppercase().as_str(),
                            "REQUEST_HEADERS"
                                | "REQUEST_HEADERS_NAMES"
                                | "RESPONSE_HEADERS"
                                | "RESPONSE_HEADERS_NAMES"
                                | "ARGS_GET"
                                | "ARGS_GET_NAMES"
                                | "ARGS_NAMES"
                                | "ARGS_POST_NAMES"
                                | "ARGS_POST"
                        ) || (targets.len() == 1
                            && !target.excluded
                            && target.variable.eq_ignore_ascii_case("ARGS"))
                        {
                            target.selector.is_some_and(|selector| {
                                let selector = selector.trim_matches(['\'', '"']);
                                selector.starts_with('/') && selector.ends_with('/')
                            })
                        } else {
                            false
                        }
                    });
                    let custom_excluded = targets
                        .iter()
                        .filter(|t| {
                            t.excluded
                                && !crate::variables::supports_name(
                                    &t.variable.to_ascii_uppercase(),
                                )
                                && variables.get(&t.variable.to_ascii_uppercase()).is_some()
                        })
                        .collect::<Vec<_>>();
                    if !custom_excluded.is_empty() {
                        let family = custom_excluded[0].variable.to_ascii_uppercase();
                        let positive = targets
                            .iter()
                            .filter(|t| !t.excluded && t.variable.eq_ignore_ascii_case(&family))
                            .collect::<Vec<_>>();
                        // A custom collection has one positive provider target;
                        // any number of named exclusions for that same family
                        // compose as a union of keys to omit.
                        if positive.len() != 1
                            || targets
                                .iter()
                                .any(|t| !t.variable.eq_ignore_ascii_case(&family))
                            || custom_excluded
                                .iter()
                                .any(|target| target.selector.is_none())
                        {
                            return Err(LoadError::unsupported(
                                line,
                                "unsupported custom collection exclusion",
                            ));
                        }
                    }
                    for target in &targets {
                        if crate::geo_selector::is_geo(target.variable)
                            && target
                                .selector
                                .is_some_and(|s| s.starts_with('/') && s.contains('|'))
                        {
                            return Err(LoadError::new(
                                line,
                                "GEO name patterns containing a pipe must be quoted",
                            ));
                        }
                        if target.excluded && target.variable.eq_ignore_ascii_case("&GEO") {
                            return Err(LoadError::new(line, "a GEO count cannot be an exclusion"));
                        }
                        if matches!(
                            target.variable.to_ascii_uppercase().as_str(),
                            "MATCHED_VARS" | "MATCHED_VARS_NAMES"
                        ) && target.selector.is_some_and(|selector| {
                            selector.contains('|')
                                && !(selector.starts_with('\'') && selector.ends_with('\''))
                                && !(selector.starts_with('"') && selector.ends_with('"'))
                        }) {
                            return Err(LoadError::new(
                                line,
                                "unquoted pipe is a target separator in matched-variable selectors",
                            ));
                        }
                        if matches!(
                            target.variable.to_ascii_uppercase().as_str(),
                            "REQUEST_HEADERS"
                                | "REQUEST_HEADERS_NAMES"
                                | "RESPONSE_HEADERS"
                                | "RESPONSE_HEADERS_NAMES"
                                | "REQUEST_COOKIES"
                                | "ARGS"
                                | "ARGS_GET"
                                | "ARGS_POST"
                        ) && !matches!(
                            operator,
                            MethodOperator::String(_)
                                | MethodOperator::Numeric(_)
                                | MethodOperator::IpMatch(_)
                                | MethodOperator::DetectSqli
                                | MethodOperator::DetectXss
                                | MethodOperator::UnconditionalMatch
                                | MethodOperator::NoMatch
                                | MethodOperator::GeoLookup
                                | MethodOperator::Phrase(_)
                                | MethodOperator::Regex { .. }
                                | MethodOperator::Custom(_)
                                | MethodOperator::ValidateByteRange(_)
                                | MethodOperator::ValidateUrlEncoding
                                | MethodOperator::ValidateUtf8Encoding
                        ) {
                            return Err(LoadError::new(
                                line,
                                "unsupported operator for collection variable",
                            ));
                        }
                        if matches!(operator, MethodOperator::Numeric(_))
                            && matches!(
                                target.variable.to_ascii_uppercase().as_str(),
                                "REQUEST_HEADERS"
                                    | "RESPONSE_HEADERS"
                                    | "REQUEST_COOKIES"
                                    | "ARGS"
                                    | "ARGS_GET"
                                    | "ARGS_POST"
                            )
                            && !matches!(
                                target.variable.to_ascii_uppercase().as_str(),
                                "ARGS"
                                    | "ARGS_GET"
                                    | "ARGS_POST"
                                    | "ARGS_NAMES"
                                    | "ARGS_GET_NAMES"
                                    | "ARGS_POST_NAMES"
                            )
                            && !(target.variable.eq_ignore_ascii_case("REQUEST_HEADERS")
                                && target.selector.is_some())
                            && !(target.variable.eq_ignore_ascii_case("RESPONSE_HEADERS")
                                && target.selector.is_some())
                            && !(target
                                .variable
                                .eq_ignore_ascii_case("REQUEST_HEADERS_NAMES")
                                && target.selector.is_some())
                            && !(target
                                .variable
                                .eq_ignore_ascii_case("RESPONSE_HEADERS_NAMES")
                                && target.selector.is_some())
                        {
                            return Err(LoadError::new(
                                line,
                                "unsupported numeric collection variable",
                            ));
                        }
                        let selector = target.selector.map_or_else(
                            || target.variable.to_owned(),
                            |s| format!("{}:{s}", target.variable),
                        );
                        let family = target.variable.to_ascii_uppercase();
                        let supported = crate::geo_selector::is_geo(&family)
                            || ((family == "GLOBAL" || family == "SESSION")
                                && target.selector.is_some_and(|name| !name.is_empty()))
                            || family.strip_prefix("GLOBAL.").is_some_and(|name| {
                                !name.is_empty()
                                    && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                            })
                            || matches!(
                                family.as_str(),
                                "MATCHED_VAR"
                                    | "MATCHED_VAR_NAME"
                                    | "MATCHED_VARS"
                                    | "MATCHED_VARS_NAMES"
                                    | "REQUEST_METHOD"
                                    | "MODSEC_BUILD"
                                    | "HIGHEST_SEVERITY"
                                    | "REQUEST_PROTOCOL"
                                    | "REQUEST_LINE"
                                    | "REQBODY_PROCESSOR"
                                    | "MSC_PCRE_ERROR"
                                    | "MSC_PCRE_LIMITS_EXCEEDED"
                                    | "REQBODY_ERROR"
                                    | "URLENCODED_ERROR"
                                    | "REQBODY_PROCESSOR_ERROR"
                                    | "INBOUND_DATA_ERROR"
                                    | "OUTBOUND_DATA_ERROR"
                                    | "REQBODY_ERROR_MSG"
                                    | "REQBODY_PROCESSOR_ERROR_MSG"
                                    | "RESPONSE_STATUS"
                                    | "STATUS"
                                    | "STATUS_LINE"
                                    | "RESPONSE_PROTOCOL"
                                    | "RESPONSE_CONTENT_TYPE"
                                    | "RESPONSE_CONTENT_LENGTH"
                                    | "RESPONSE_BODY"
                                    | "RESPONSE_HEADERS"
                                    | "RESPONSE_HEADERS_NAMES"
                                    | "UNIQUE_ID"
                                    | "REMOTE_ADDR"
                                    | "REMOTE_HOST"
                                    | "REMOTE_USER"
                                    | "REMOTE_PORT"
                                    | "SERVER_ADDR"
                                    | "SERVER_PORT"
                                    | "SERVER_NAME"
                                    | "REQUEST_URI"
                                    | "REQUEST_URI_RAW"
                                    | "REQUEST_URI_PATH"
                                    | "PATH_INFO"
                                    | "REQUEST_FILENAME"
                                    | "REQUEST_BASENAME"
                                    | "QUERY_STRING"
                                    | "REQUEST_HEADERS"
                                    | "REQUEST_BODY"
                                    | "REQUEST_BODY_LENGTH"
                                    | "FULL_REQUEST"
                                    | "FULL_REQUEST_LENGTH"
                                    | "REQUEST_HEADERS_NAMES"
                                    | "REQUEST_HEADERS_COUNT"
                                    | "REQUEST_COOKIES"
                                    | "REQUEST_COOKIES_NAMES"
                                    | "REQUEST_COOKIES_COUNT"
                                    | "FILES"
                                    | "FILES_NAMES"
                                    | "FILES_SIZES"
                                    | "ARGS"
                                    | "ARGS_GET"
                                    | "ARGS_POST"
                                    | "ARGS_NAMES"
                                    | "ARGS_COUNT"
                                    | "ARGS_GET_NAMES"
                                    | "ARGS_POST_NAMES"
                                    | "ARGS_GET_COUNT"
                                    | "ARGS_POST_COUNT"
                                    | "ARGS_COMBINED_SIZE"
                                    | "FILES_COMBINED_SIZE"
                                    | "MULTIPART_PART_HEADERS"
                                    | "MULTIPART_NAME"
                                    | "MULTIPART_FILENAME"
                                    | "MULTIPART_FILENAME_CHARSET"
                                    | "MULTIPART_FILENAME_LANGUAGE"
                                    | "MULTIPART_STRICT_ERROR"
                                    | "MULTIPART_INVALID_QUOTING"
                                    | "MULTIPART_LF_LINE"
                                    | "MULTIPART_CRLF_LF_LINES"
                                    | "MULTIPART_BOUNDARY_QUOTED"
                                    | "MULTIPART_BOUNDARY_WHITESPACE"
                                    | "MULTIPART_UNMATCHED_BOUNDARY"
                                    | "AUTH_TYPE"
                                    | "SESSIONID"
                                    | "USERID"
                                    | "XML"
                                    | "WEBAPPID"
                                    | "TIME_EPOCH"
                                    | "TIME"
                                    | "DURATION"
                                    | "TIME_HOUR"
                                    | "TIME_MIN"
                                    | "TIME_SEC"
                                    | "TIME_YEAR"
                                    | "TIME_MON"
                                    | "TIME_DAY"
                                    | "TIME_WDAY"
                            ) && target.selector.is_none()
                            || variables.get(&family).is_some()
                            || (selector.contains(':')
                                && matches!(
                                    family.as_str(),
                                    "REQUEST_HEADERS"
                                        | "REQUEST_HEADERS_NAMES"
                                        | "RESPONSE_HEADERS"
                                        | "RESPONSE_HEADERS_NAMES"
                                        | "REQUEST_COOKIES"
                                        | "ENV"
                                        | "ARGS"
                                        | "ARGS_GET"
                                        | "ARGS_POST"
                                        | "MULTIPART_NAME"
                                        | "MULTIPART_FILENAME"
                                        | "MULTIPART_FILENAME_CHARSET"
                                        | "MULTIPART_FILENAME_LANGUAGE"
                                        | "ARGS_NAMES"
                                        | "ARGS_GET_NAMES"
                                        | "ARGS_POST_NAMES"
                                        | "MULTIPART_PART_HEADERS"
                                        | "FILES"
                                        | "FILES_SIZES"
                                        | "SESSIONID"
                                        | "USERID"
                                        | "XML"
                                ));
                        if !supported
                            && !(matches!(family.as_str(), "MATCHED_VARS" | "MATCHED_VARS_NAMES")
                                && target.selector.is_some_and(|key| !key.is_empty()))
                            && !(target.variable.eq_ignore_ascii_case("RULE")
                                && target.selector.as_ref().is_some_and(|s| {
                                    s.eq_ignore_ascii_case("id")
                                        || s.eq_ignore_ascii_case("msg")
                                        || s.eq_ignore_ascii_case("rev")
                                        || s.eq_ignore_ascii_case("severity")
                                        || s.eq_ignore_ascii_case("logdata")
                                }))
                            && variables.get(&family).is_none()
                        {
                            return Err(LoadError::unsupported(line, "unsupported variable"));
                        }
                    }
                    RuleCondition::RequestVariables {
                        updated_target_indices: Vec::new(),
                        msg_physical_identity_indices: Vec::new(),
                        custom_variables: targets
                            .iter()
                            .map(|target| variables.get(&target.variable.to_ascii_uppercase()))
                            .collect(),
                        geo_selectors: targets
                            .iter()
                            .map(|t| {
                                crate::geo_selector::GeoSelector::compile(t, &targets)
                                    .map_err(|e| LoadError::new(line, e.to_string()))
                            })
                            .collect::<Result<_, _>>()?,
                        custom_exclusions: targets
                            .iter()
                            .map(|target| {
                                if target.excluded {
                                    Vec::new()
                                } else {
                                    targets
                                        .iter()
                                        .filter(|excluded| {
                                            excluded.excluded
                                                && excluded
                                                    .variable
                                                    .eq_ignore_ascii_case(target.variable)
                                        })
                                        .filter_map(|excluded| excluded.selector)
                                        .map(|name| {
                                            name.trim_matches(['\'', '"']).as_bytes().to_vec()
                                        })
                                        .collect()
                                }
                            })
                            .collect(),
                        selectors: targets
                            .iter()
                            .map(|t| {
                                // Exclusions for noncompiled scalar families must
                                // not be treated as positive legacy selectors.
                                // Keep an empty slot so compiled candidate positions
                                // continue to correspond to the original target order.
                                if crate::geo_selector::is_geo(t.variable) {
                                    if t.excluded {
                                        String::new()
                                    } else {
                                        t.selector.map_or_else(
                                            || t.variable.to_owned(),
                                            |s| format!("{}:{s}", t.variable),
                                        )
                                    }
                                } else if !matches!(
                                    t.variable.to_ascii_uppercase().as_str(),
                                    "REQUEST_HEADERS"
                                        | "REQUEST_HEADERS_NAMES"
                                        | "RESPONSE_HEADERS"
                                        | "RESPONSE_HEADERS_NAMES"
                                        | "ARGS"
                                        | "ARGS_GET"
                                        | "ARGS_POST"
                                        | "ARGS_NAMES"
                                        | "ARGS_GET_NAMES"
                                        | "ARGS_POST_NAMES"
                                        | "REQUEST_COOKIES"
                                ) && (t.excluded
                                    || targets.iter().any(|excluded| {
                                        excluded.excluded
                                            && excluded.variable.eq_ignore_ascii_case(t.variable)
                                            && (excluded.selector.is_none()
                                                || excluded.selector.is_some_and(|key| {
                                                    t.selector.is_some_and(|positive| {
                                                        positive
                                                            .trim_matches(['\'', '"'])
                                                            .eq_ignore_ascii_case(
                                                                key.trim_matches(['\'', '"']),
                                                            )
                                                    })
                                                }))
                                    })
                                    || (!crate::variables::supports_name(
                                        &t.variable.to_ascii_uppercase(),
                                    ) && variables
                                        .get(&t.variable.to_ascii_uppercase())
                                        .is_some()
                                        && targets.iter().any(|excluded| {
                                            excluded.excluded
                                                && excluded
                                                    .variable
                                                    .eq_ignore_ascii_case(t.variable)
                                                && excluded.selector.is_some_and(|key| {
                                                    t.selector.is_some_and(|positive| {
                                                        positive
                                                            .trim_matches(['\'', '"'])
                                                            .eq_ignore_ascii_case(
                                                                key.trim_matches(['\'', '"']),
                                                            )
                                                    })
                                                })
                                        })))
                                {
                                    String::new()
                                } else {
                                    t.selector.map_or_else(
                                        || t.variable.to_owned(),
                                        |s| format!("{}:{s}", t.variable),
                                    )
                                }
                            })
                            .collect(),
                        compiled_targets: (has_exclusions || has_regex_selector)
                            .then(|| {
                                // The compiled selector operates on collection members;
                                // retain scalar targets in the legacy resolver.
                                let collection_targets = targets
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, target)| {
                                        matches!(
                                            target.variable.to_ascii_uppercase().as_str(),
                                            "REQUEST_HEADERS"
                                                | "RESPONSE_HEADERS"
                                                | "REQUEST_HEADERS_NAMES"
                                                | "RESPONSE_HEADERS_NAMES"
                                                | "ARGS"
                                                | "ARGS_GET"
                                                | "ARGS_POST"
                                                | "ARGS_NAMES"
                                                | "ARGS_GET_NAMES"
                                                | "ARGS_POST_NAMES"
                                                | "REQUEST_COOKIES"
                                        )
                                    })
                                    .map(|(_, target)| {
                                        let prefix = if target.excluded { "!" } else { "" };
                                        match target.selector {
                                            Some(selector)
                                                if !has_exclusions
                                                    && targets.len() == 1
                                                    && target
                                                        .variable
                                                        .eq_ignore_ascii_case("ARGS")
                                                    && selector.starts_with('/')
                                                    && selector.ends_with('/') =>
                                            {
                                                // New ordinary combined-query patterns are caseless.
                                                // Keep existing exclusion/form matcher behavior separate;
                                                // inline PCRE case overrides still take precedence.
                                                format!(
                                                    "{}:/(?i){}/",
                                                    target.variable,
                                                    &selector[1..selector.len() - 1]
                                                )
                                            }
                                            Some(selector) => {
                                                format!("{prefix}{}:{selector}", target.variable)
                                            }
                                            None => format!("{prefix}{}", target.variable),
                                        }
                                    })
                                    .collect::<Vec<_>>();
                                let collection_positions = targets
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, target)| {
                                        matches!(
                                            target.variable.to_ascii_uppercase().as_str(),
                                            "REQUEST_HEADERS"
                                                | "RESPONSE_HEADERS"
                                                | "REQUEST_HEADERS_NAMES"
                                                | "RESPONSE_HEADERS_NAMES"
                                                | "ARGS"
                                                | "ARGS_GET"
                                                | "ARGS_POST"
                                                | "ARGS_NAMES"
                                                | "ARGS_GET_NAMES"
                                                | "ARGS_POST_NAMES"
                                                | "REQUEST_COOKIES"
                                        )
                                    })
                                    .map(|(position, _)| position)
                                    .collect::<Vec<_>>();
                                if collection_targets.is_empty() {
                                    return Ok(None);
                                }
                                let collection_targets = collection_targets.join("|");
                                crate::target_list::Compiled::new_positioned(
                                    &collection_targets,
                                    &collection_positions,
                                )
                                .map(Some)
                                .map_err(|e| LoadError::new(line, e.to_string()))
                            })
                            .transpose()?
                            .flatten(),
                        operator,
                        parameter: parameter.to_owned(),
                        negated,
                    }
                };
                // multiMatch has explicit round evaluators for request-variable
                // candidates and ordinary scalar TX values. Other condition
                // families (including IP and TX collection forms) remain
                // unsupported and are rejected rather than silently ignored.
                let standalone_tx_count_rounds = !chain
                    && parent.is_none()
                    && !effective_deny
                    && redirect_path.is_none()
                    && matches!(
                        &condition,
                        RuleCondition::TxCount {
                            operator: MethodOperator::Numeric(_)
                                | MethodOperator::String(_)
                                | MethodOperator::Regex { negated: false, .. },
                            negated: false,
                            ..
                        }
                    );
                if multi_match
                    && !standalone_tx_count_rounds
                    && !matches!(
                        condition,
                        RuleCondition::RequestVariables { .. } | RuleCondition::TxValue { .. }
                    )
                    && !matches!(&condition, RuleCondition::RequestCount { selector, .. }
                        if is_multimatch_plain_argument_count(selector))
                {
                    return Err(LoadError::new(
                        line,
                        "multiMatch is supported only for request-variable and scalar TX conditions, plus ARGS_GET/ARGS_POST counts and standalone positive non-disruptive TX counts",
                    ));
                }
                if effective_deny && redirect_path.is_some() {
                    return Err(LoadError::new(
                        line,
                        "redirect cannot be combined with deny",
                    ));
                }
                if terminal_message.is_some() {
                    message = terminal_message;
                }
                if let Some(scope) = allow_scope {
                    compiled_actions.push(RuleAction::Allow(scope));
                } else if effective_deny {
                    compiled_actions.push(RuleAction::Deny {
                        status: if status == 200 { 403 } else { status },
                    });
                } else if let Some(path) = redirect_path {
                    compiled_actions.push(RuleAction::Redirect {
                        path,
                        status,
                        expand: false,
                    });
                } else if inherited.is_none() && pass && compiled_actions.is_empty() {
                    compiled_actions.push(RuleAction::Pass);
                }
                if let Some(count) = skip {
                    compiled_actions.push(RuleAction::Skip { count });
                }
                if let Some(marker) = skip_after {
                    compiled_actions.push(RuleAction::SkipAfter { marker });
                }
                if message.is_some() {
                    explicit_message_ids.insert(id);
                }
                if explicit_log {
                    explicit_log_ids.insert(id);
                }
                if severity.is_some() {
                    explicit_severity_ids.insert(id);
                }
                if logdata.is_some() {
                    explicit_logdata_ids.insert(id);
                }
                // Default tags are applied after all declarations are known,
                // so a later declaration also affects earlier rules in phase.
                let effective_tags = tags;
                rules.push(Rule {
                    phase_default_actions: 0..0,
                    xml_namespaces,
                    condition,
                    actions: if inherited.is_none() && compiled_actions.is_empty() && pass {
                        vec![RuleAction::Pass, RuleAction::Deny { status }]
                    } else {
                        compiled_actions
                    },
                    chain,
                    continuation_member: parent.is_some(),
                    id,
                    phase,
                    transformations,
                    multi_match,
                    delivery_log: delivery_log_override
                        .unwrap_or_else(|| effective_log_default.map_or(log, |d| d.0.log)),
                    log: if explicit_log {
                        log
                    } else if audit_logging.is_some() {
                        inherited.as_ref().map_or(log, |d| d.log)
                    } else {
                        effective_log_default.map_or(log, |d| d.0.log)
                    },
                    message: message.or_else(|| {
                        inherited.as_ref().and_then(|_| {
                            inherited_default.and_then(|default| default.1.message.clone())
                        })
                    }),
                    action_update_message: None,
                    canceled_update_redirect: false,
                    logdata,
                    assignment_variables: Default::default(),
                    logdata_variables: Default::default(),
                    action_update_logdata: None,
                    tags: effective_tags,
                    chain_tag_segment_lengths: None,
                    version,
                    revision,
                    severity,
                    severity_updates: Vec::new(),
                    default_severity: inherited_default.and_then(|d| d.1.severity.clone()),
                    accuracy,
                    maturity,
                    audit_logging: audit_logging.or_else(|| {
                        inherited
                            .as_ref()
                            .filter(|d| d.audit_log_explicit)
                            .map(|d| d.audit_log)
                    }),
                    inventory_kind: Some(crate::EnrolledRuleKind::SecRule),
                    inventory_declared_id: explicit_id.then_some(id),
                    inventory_chained: chain,
                    message_origin: None,
                });
                rule_lines.push(Some(line));
            }
        }
    }
    let marker_count = rules
        .iter()
        .filter(|r| matches!(r.condition, RuleCondition::Marker { .. }))
        .count();
    // SecAction declarations are unconditional standalone rules. Their phase
    // scheduling is fixed at declaration time, but the phase's final
    // SecDefaultAction log choice applies retroactively (unlike action
    // inheritance, which is intentionally not copied to SecAction).
    for (index, explicit_log) in standalone_action_explicit_logs {
        if !explicit_log
            && let Some((default, _)) = phase_defaults
                .get(rules[index].phase.saturating_sub(1) as usize)
                .and_then(Option::as_ref)
        {
            rules[index].log = default.log;
            rules[index].delivery_log = default.log;
        }
    }
    let mut transforms_by_id = std::collections::HashMap::new();
    let mut flow_by_id = std::collections::HashMap::<_, Vec<ActionUpdateFlow>>::new();
    for (
        rule_id,
        transformations,
        reset_transformations,
        message,
        severity,
        tags,
        logdata,
        log,
        setvars,
        flow,
    ) in action_updates
    {
        flow_by_id.entry(rule_id).or_default().extend(flow);
        let updated = transforms_by_id.entry(rule_id).or_insert_with(Vec::new);
        if reset_transformations {
            updated.clear();
        }
        updated.extend(transformations);
        if let Some(rule) = rules.iter_mut().find(|rule| rule.id == rule_id) {
            // Declared log/nolog actions take precedence. Updates can change
            // the default logging setting when no explicit declaration exists.
            if !explicit_log_ids.contains(&rule_id)
                && let Some(log) = log
            {
                rule.log = log;
                rule.delivery_log = log;
            }
            if let Some(severity) = severity.as_ref() {
                rule.severity_updates.push(severity.clone());
            }
            rule.tags.extend(tags);
            if let Some(message) = message
                && !explicit_message_ids.contains(&rule_id)
            {
                rule.action_update_message = Some(message);
            }
            if let Some(severity) = severity
                && !explicit_severity_ids.contains(&rule_id)
            {
                rule.severity = Some(severity);
            }
            if let Some(logdata) = logdata {
                // Action-update logdata is a runtime overlay: declaration-time
                // values retain precedence, while an omitted value is supplied
                // by the last matching update.
                if !explicit_logdata_ids.contains(&rule_id) {
                    rule.action_update_logdata = Some(logdata);
                }
            }
            // Native applies updated actions after the rule's original actions.
            rule.actions.extend(setvars);
        }
    }
    for rule in &mut rules {
        if let Some(flow) = flow_by_id.remove(&rule.id).filter(|flow| !flow.is_empty()) {
            if rule
                .actions
                .iter()
                .any(|action| matches!(action, RuleAction::SetRuleEngine(_)))
            {
                return Err(LoadError::unsupported(
                    declaration_lines.get(&rule.id).copied().unwrap_or(1),
                    "flow action updates combined with ctl:ruleEngine are unsupported",
                ));
            }
            // Native executes all runtime updates in source order and suppresses
            // the declared disruption (including block's inherited action).
            // Pass clears a pending intervention, but not an earlier allow scope.
            let mut allow = None;
            let mut redirect = None;
            let mut saw_redirect = false;
            for action in flow {
                match action {
                    ActionUpdateFlow::Allow(scope) => allow = Some(scope),
                    ActionUpdateFlow::Pass => redirect = None,
                    ActionUpdateFlow::Redirect(path) => {
                        saw_redirect = true;
                        redirect = Some(path);
                    }
                }
            }
            rule.canceled_update_redirect = saw_redirect && redirect.is_none();
            rule.actions.retain(|action| {
                !matches!(
                    action,
                    RuleAction::Allow(_)
                        | RuleAction::Pass
                        | RuleAction::Deny { .. }
                        | RuleAction::Redirect { .. }
                )
            });
            if let Some(scope) = allow {
                rule.actions.push(RuleAction::Allow(scope));
            }
            if let Some(path) = redirect {
                // Declared status executes after the update in native, without
                // redirect's ordinary 301..307 normalization.
                let status = declared_statuses.get(&rule.id).copied().unwrap_or_else(|| {
                    phase_defaults
                        .get(rule.phase.saturating_sub(1) as usize)
                        .and_then(Option::as_ref)
                        .map(|(default, _)| default.status)
                        .filter(|status| (301..=307).contains(status))
                        .unwrap_or(302)
                });
                rule.actions.push(RuleAction::Redirect {
                    path,
                    status,
                    expand: true,
                });
            }
        }
        if let Some(transformations) = transforms_by_id.remove(&rule.id) {
            rule.transformations.extend(transformations);
        }
    }
    let marker_names: std::collections::HashSet<_> = rules
        .iter()
        .filter_map(|r| match &r.condition {
            RuleCondition::Marker { name } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    if marker_names.len() != marker_count {
        return Err(LoadError::new(1, "duplicate SecMarker name"));
    }
    // Lower source chain members into one executable rule so predicates gate
    // all starter and continuation actions together.
    let mut grouped = Vec::with_capacity(rules.len());
    let mut index = 0;
    while index < rules.len() {
        let starter_index = index;
        let mut starter = rules[index].clone();
        let starter_line = rule_lines[index];
        index += 1;
        let mut deferred_actions = Vec::new();
        if starter.chain {
            // Native executes full-match actions while unwinding leaf to root.
            // The nearest-to-starter explicit status wins; a runtime phase
            // default on the starter also overwrites all descendant statuses.
            // Only fold into Deny: status itself must not create disruption.
            let mut chain_status = source_statuses.get(&starter_index).copied().or_else(|| {
                phase_defaults[starter.phase as usize - 1]
                    .as_ref()
                    .and_then(|(_, metadata)| metadata.status)
            });
            let mut chain_tag_segment_lengths = vec![starter.tags.len()];
            let mut chain_message_seen = starter.message.is_some();
            let mut chain_logdata_seen = starter.logdata.is_some();
            let mut member_metadata = crate::ChainMemberMetadata {
                message: starter.message.clone(),
                logdata: starter.logdata.clone(),
            };
            let mut conditions = vec![RuleCondition::ChainMember {
                condition: Box::new(starter.condition.clone()),
                transformations: starter.transformations.clone(),
                multi_match: starter.multi_match,
                actions: starter.actions.clone(),
                rule_id: starter.id,
                metadata: member_metadata.clone(),
            }];
            let mut next_link = index;
            while rules
                .get(next_link)
                .is_some_and(|rule| rule.inventory_kind == Some(crate::EnrolledRuleKind::SecAction))
            {
                next_link += 1;
            }
            if !rules
                .get(next_link)
                .is_some_and(|member| member.continuation_member)
            {
                // v3.0.17 treats a chain starter at the physical end of this
                // compiled source as an executable rule: its condition and
                // actions (including setvar) run, but it has no completed
                // chain message to retain. This is deliberately limited to
                // EOF; an intervening non-continuation remains an error, and
                // chains are never continued across separately loaded sources.
                if index == rules.len()
                    || (rules.get(index).is_some_and(|rule| {
                        rule.inventory_kind == Some(crate::EnrolledRuleKind::SecAction)
                    }) && rules[index..].iter().all(|rule| {
                        rule.inventory_kind == Some(crate::EnrolledRuleKind::SecAction)
                    }))
                {
                    starter.chain = false;
                    starter.log = false;
                    starter.delivery_log = false;
                    starter.message = None;
                    starter.logdata = None;
                    grouped.push((starter, starter_line));
                    continue;
                }
                return Err(LoadError::new(1, "unterminated rule chain"));
            }
            while index < next_link {
                deferred_actions.push((rules[index].clone(), rule_lines[index]));
                index += 1;
            }
            while let Some(member) = rules.get(index).filter(|member| member.continuation_member) {
                chain_status = chain_status.or_else(|| source_statuses.get(&index).copied());
                // Native v3.0.17 retains the starter as the message owner,
                // while each scalar message field comes from the highest
                // ancestor that specifies it. Tags are accumulated from the
                // leaf toward the starter, preserving duplicates.
                if !chain_message_seen && member.message.is_some() {
                    chain_message_seen = true;
                    starter.message.clone_from(&member.message);
                }
                if !chain_logdata_seen && member.logdata.is_some() {
                    chain_logdata_seen = true;
                    starter.logdata.clone_from(&member.logdata);
                }
                chain_tag_segment_lengths.push(member.tags.len());
                starter.tags.splice(0..0, member.tags.iter().cloned());
                if member.message.is_some() {
                    member_metadata.message.clone_from(&member.message);
                }
                if member.logdata.is_some() {
                    member_metadata.logdata.clone_from(&member.logdata);
                }
                conditions.push(RuleCondition::ChainMember {
                    condition: Box::new(member.condition.clone()),
                    transformations: member.transformations.clone(),
                    multi_match: member.multi_match,
                    actions: member.actions.clone(),
                    rule_id: member.id,
                    metadata: member_metadata.clone(),
                });
                let continues = member.chain;
                starter.actions.extend(member.actions.iter().cloned());
                index += 1;
                if !continues {
                    break;
                }
                while rules.get(index).is_some_and(|rule| {
                    rule.inventory_kind == Some(crate::EnrolledRuleKind::SecAction)
                }) {
                    deferred_actions.push((rules[index].clone(), rule_lines[index]));
                    index += 1;
                }
                if index == rules.len() {
                    return Err(LoadError::new(1, "unterminated rule chain"));
                }
            }
            starter.actions.retain(|action| {
                !matches!(action, RuleAction::SetVar { expression } if {
                    expression.get(..10).is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"setvar:TX."))
                })
            });
            if let Some(status) = chain_status {
                for action in &mut starter.actions {
                    if let RuleAction::Deny { status: value } = action {
                        *value = if status == 200 { 403 } else { status };
                    }
                }
            }
            starter.condition = RuleCondition::All(conditions);
            starter.chain = false;
            // Collected starter-to-leaf; the tag stream is leaf-to-starter.
            chain_tag_segment_lengths.reverse();
            starter.chain_tag_segment_lengths = Some(chain_tag_segment_lengths);
        }
        grouped.push((starter, starter_line));
        grouped.extend(deferred_actions);
        // The group remains at its starter's position; independent actions
        // are kept immediately after it and retain their declaration order.
        // (Only moved while a later child links the open chain.)
    }
    // Preserve only diagnostic metadata for ordinarily configured inapplicability.
    // The eligibility predicate and physical removal below remain unchanged.
    let mut debug_removed_rules = Vec::new();
    let mut retained_index = 0;
    grouped.retain(|(rule, _)| {
        let metadata_removal = metadata_removals.iter().find(|(selector, by_tag)| {
            if *by_tag {
                rule.tags.iter().any(|tag| tag == selector)
            } else {
                rule.message.as_deref() == Some(selector.as_str())
            }
        });
        let id_removed = startup_removals
            .iter()
            .any(|(a, b)| (u64::from(*a)..=u64::from(*b)).contains(&rule.id));
        let removed = metadata_removal.is_some() || id_removed;
        if removed && crate::evaluate::ordinary_debug_rule(rule) {
            debug_removed_rules.push(crate::evaluate::RemovedRuleDebug {
                before_index: retained_index,
                phase: rule.phase,
                rule_id: rule.id,
                reason: if id_removed {
                    "SecRuleRemoveById"
                } else if metadata_removal.is_some_and(|(_, by_tag)| *by_tag) {
                    "SecRuleRemoveByTag"
                } else {
                    "SecRuleRemoveByMsg"
                },
            });
        }
        if !removed {
            retained_index += 1;
        }
        !removed
    });
    let (mut grouped, retained_rule_lines): (Vec<_>, Vec<_>) = grouped.into_iter().unzip();
    declaration_lines.retain(|id, _| grouped.iter().any(|rule| rule.id == *id));
    for (tag, target, line) in tag_target_updates {
        let parsed = crate::target_list::parse(&target)
            .map_err(|_| LoadError::new(line, "invalid target update list"))?;
        if parsed.iter().all(|target| target.excluded) {
            validate_metadata_exclusions(&parsed, line)?;
            metadata_target_exclusions.push((tag, true, target, line));
            continue;
        }
        if parsed.iter().any(|target| {
            target.excluded
                || target.selector.is_none()
                || !matches!(
                    target.variable.to_ascii_uppercase().as_str(),
                    "ARGS" | "ARGS_GET" | "ARGS_POST"
                )
        }) {
            return Err(LoadError::unsupported(
                line,
                "only positive named argument selectors are supported for SecRuleUpdateTargetByTag",
            ));
        }
        for target in parsed {
            let addition = format!("{}:{}", target.variable, target.selector.unwrap_or(""));
            for rule in &mut grouped {
                if !rule.tags.iter().any(|rule_tag| rule_tag == &tag) {
                    continue;
                }
                lower_updated_argument_count(rule, &addition, line)?;
                match &mut rule.condition {
                    RuleCondition::RequestVariables {
                        selectors,
                        updated_target_indices,
                        compiled_targets,
                        ..
                    } => {
                        if let Some(compiled) = compiled_targets {
                            compiled
                                .append_positioned(&addition, &[selectors.len()])
                                .map_err(|error| LoadError::new(line, error.to_string()))?;
                        }
                        updated_target_indices.push(selectors.len());
                        selectors.push(addition.clone());
                    }
                    _ => {
                        return Err(LoadError::unsupported(
                            line,
                            "tag target update matched a rule with unsupported target form",
                        ));
                    }
                }
            }
        }
    }
    for (message, target, line) in msg_target_updates {
        let parsed = crate::target_list::parse(&target)
            .map_err(|_| LoadError::new(line, "invalid target update list"))?;
        if parsed.iter().all(|target| target.excluded) {
            validate_metadata_exclusions(&parsed, line)?;
            metadata_target_exclusions.push((message, false, target, line));
            continue;
        }
        if parsed.len() != 1
            || parsed[0].excluded
            || parsed[0].selector.is_none()
            || !matches!(
                parsed[0].variable.to_ascii_uppercase().as_str(),
                "REQUEST_HEADERS" | "ARGS" | "ARGS_GET" | "ARGS_POST" | "RESOURCE" | "TX"
            )
            || ((parsed[0].variable.eq_ignore_ascii_case("RESOURCE")
                || parsed[0].variable.eq_ignore_ascii_case("TX"))
                && !parsed[0].selector.is_some_and(|name| {
                    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                }))
        {
            return Err(LoadError::unsupported(
                line,
                "only one positive named argument, REQUEST_HEADERS, RESOURCE or literal TX selector is supported for SecRuleUpdateTargetByMsg",
            ));
        }
        // ModSecurity stores a ByMsg argument target with a canonical family
        // name and a lowercase selector. Keep this normalization local to
        // this directive; ordinary rule and ByTag target spelling is separate.
        let selector = parsed[0].selector.unwrap_or("").trim_matches(['\'', '"']);
        let addition = if parsed[0].variable.eq_ignore_ascii_case("RESOURCE")
            || parsed[0].variable.eq_ignore_ascii_case("TX")
        {
            format!("{}:{selector}", parsed[0].variable.to_ascii_uppercase())
        } else {
            format!(
                "{}:{}",
                parsed[0].variable.to_ascii_uppercase(),
                selector.to_ascii_lowercase()
            )
        };
        for rule in &mut grouped {
            if rule.message.as_deref() != Some(message.as_str()) {
                continue;
            }
            if matches!(rule.condition, RuleCondition::TxValue { .. }) && rule.multi_match {
                return Err(LoadError::unsupported(
                    line,
                    "multiMatch with scalar TX target updates is unsupported",
                ));
            }
            lower_updated_argument_count(rule, &addition, line)?;
            match &mut rule.condition {
                RuleCondition::RequestVariables {
                    selectors,
                    updated_target_indices,
                    msg_physical_identity_indices,
                    compiled_targets,
                    operator,
                    negated,
                    ..
                } => {
                    if parsed[0].variable.eq_ignore_ascii_case("TX")
                        && (rule.multi_match
                            || !rule.assignment_variables.is_empty()
                            || rule.actions.iter().any(|action| match action {
                                RuleAction::Custom { .. } => true,
                                RuleAction::SetVar { expression } => {
                                    !expression.get(..10).is_some_and(|prefix| {
                                        prefix.eq_ignore_ascii_case(b"setvar:TX.")
                                    }) && !expression.get(..11).is_some_and(|prefix| {
                                        prefix.eq_ignore_ascii_case(b"setvar:!TX.")
                                    })
                                }
                                _ => false,
                            })
                            || *negated
                            || !matches!(
                                operator,
                                MethodOperator::String(_)
                                    | MethodOperator::Regex { negated: false, .. }
                            )
                            || !selectors.iter().all(|target| {
                                target.split_once(':').is_some_and(|(family, _)| {
                                    family.eq_ignore_ascii_case("ARGS_GET")
                                        || family.eq_ignore_ascii_case("TX")
                                })
                            }))
                    {
                        return Err(LoadError::unsupported(
                            line,
                            "literal TX message additions support ordinary positive query string or regex rules only",
                        ));
                    }
                    // A bare/literal original has no regex IR yet. Compile its
                    // argument dictionary before appending a pattern, rather than
                    // falling back to a literal slash-key lookup at execution.
                    if compiled_targets.is_none()
                        && ["ARGS", "ARGS_GET", "ARGS_POST"]
                            .iter()
                            .any(|family| parsed[0].variable.eq_ignore_ascii_case(family))
                        && selectors.iter().all(|target| {
                            let family = target.split(':').next().unwrap_or("");
                            ["ARGS", "ARGS_GET", "ARGS_POST"]
                                .iter()
                                .any(|name| family.eq_ignore_ascii_case(name))
                        })
                    {
                        *compiled_targets = Some(
                            crate::target_list::Compiled::new(&selectors.join("|"))
                                .map_err(|error| LoadError::new(line, error.to_string()))?,
                        );
                    }
                    if !addition.starts_with("RESOURCE:")
                        && !addition.starts_with("TX:")
                        && let Some(compiled) = compiled_targets
                    {
                        let position = selectors.len();
                        compiled
                            .append_positioned(&addition, &[position])
                            .map_err(|error| LoadError::new(line, error.to_string()))?;
                    }
                    updated_target_indices.push(selectors.len());
                    if parsed[0].variable.eq_ignore_ascii_case("ARGS_GET") {
                        msg_physical_identity_indices.push(selectors.len());
                    }
                    selectors.push(addition.clone());
                }
                RuleCondition::TxValue {
                    updated_targets,
                    operator,
                    negated,
                    ..
                } => {
                    if parsed.len() != 1
                        || parsed[0].excluded
                        || parsed[0].selector.is_none()
                        || parsed[0].selector.is_some_and(|selector| {
                            selector.starts_with('/') && selector.ends_with('/')
                        })
                        || !matches!(
                            parsed[0].variable.to_ascii_uppercase().as_str(),
                            "ARGS" | "ARGS_GET" | "ARGS_POST" | "REQUEST_HEADERS"
                        )
                    {
                        return Err(LoadError::unsupported(
                            line,
                            "scalar TX message updates support one positive named argument or request-header selector",
                        ));
                    }
                    if *negated || matches!(operator, MethodOperator::Regex { negated: true, .. }) {
                        return Err(LoadError::unsupported(
                            line,
                            "negated scalar TX target updates are unsupported",
                        ));
                    }
                    if !matches!(operator, MethodOperator::String(_)) {
                        return Err(LoadError::unsupported(
                            line,
                            "scalar TX message target updates currently support string operators only",
                        ));
                    }
                    updated_targets.push(addition.clone());
                }
                _ => {
                    return Err(LoadError::unsupported(
                        line,
                        "message target update matched a rule with unsupported target form",
                    ));
                }
            }
        }
    }
    // Exclusions filter the final union, including additions made by another
    // identity directive. Apply them last without changing positive provenance.
    for (selector, by_tag, target, line) in metadata_target_exclusions {
        for rule in &mut grouped {
            let matches = if by_tag {
                rule.tags.iter().any(|tag| tag == &selector)
            } else {
                rule.message.as_deref() == Some(selector.as_str())
            };
            if matches {
                append_metadata_exclusions(&mut rule.condition, &target, line)?;
            }
        }
    }
    for rule in &mut grouped {
        rule.default_severity = phase_defaults
            .get(rule.phase.checked_sub(1).unwrap_or(u8::MAX) as usize)
            .and_then(Option::as_ref)
            .and_then(|(_, metadata)| metadata.severity.clone());
        // Defaults apply to the completed phase table, including rules
        // declared before their phase's SecDefaultAction. Appended actions
        // preserve native ordering after explicit rule assignments.
        if let Some((_, metadata)) = phase_defaults
            .get(rule.phase.checked_sub(1).unwrap_or(u8::MAX) as usize)
            .and_then(Option::as_ref)
        {
            let assignments = metadata
                .setvars
                .iter()
                .cloned()
                .map(|expression| RuleAction::SetVar { expression });
            // Native runs phase-default assignments after explicit assignments
            // and before the effective disruptive action for both conditional
            // rules and SecAction. Appending them after Deny/Redirect loses the
            // effects when evaluation returns the intervention to the host.
            let position = rule
                .actions
                .iter()
                .position(|action| {
                    matches!(
                        action,
                        RuleAction::Deny { .. }
                            | RuleAction::Redirect { .. }
                            | RuleAction::Allow(_)
                    )
                })
                .unwrap_or(rule.actions.len());
            let assignments: Vec<_> = assignments.collect();
            rule.phase_default_actions = position..position + assignments.len();
            rule.actions.splice(position..position, assignments);
        }
        if let Some((_, metadata)) = phase_defaults
            .get(rule.phase.checked_sub(1).unwrap_or(u8::MAX) as usize)
            .and_then(Option::as_ref)
        {
            if rule.message.is_none() {
                rule.message.clone_from(&metadata.message);
            }
            if rule.logdata.is_none() {
                rule.logdata.clone_from(&metadata.logdata);
            }
            if let Some(segment_lengths) = rule.chain_tag_segment_lengths.take() {
                let mut explicit_tags = std::mem::take(&mut rule.tags).into_iter();
                let mut effective_tags = Vec::new();
                for length in segment_lengths {
                    effective_tags.extend(metadata.tags.iter().cloned());
                    effective_tags.extend(explicit_tags.by_ref().take(length));
                }
                effective_tags.extend(explicit_tags);
                rule.tags = effective_tags;
            } else {
                let mut effective_tags = metadata.tags.clone();
                effective_tags.append(&mut rule.tags);
                rule.tags = effective_tags;
            }
        }
    }
    fn reject_chain_assignment_providers(
        condition: &RuleCondition,
        variables: &crate::VariableRegistry,
    ) -> Result<(), LoadError> {
        match condition {
            RuleCondition::All(members) => {
                for member in members {
                    reject_chain_assignment_providers(member, variables)?;
                }
            }
            RuleCondition::ChainMember {
                actions, condition, ..
            } => {
                for action in actions {
                    let RuleAction::SetVar { expression } = action else {
                        continue;
                    };
                    let Ok(text) = std::str::from_utf8(expression) else {
                        continue;
                    };
                    let mut rest = text;
                    while let Some(start) = rest.find("%{") {
                        let after = &rest[start + 2..];
                        let Some(end) = after.find('}') else { break };
                        if variables
                            .get(after[..end].split([':', '.']).next().unwrap_or(""))
                            .is_some()
                        {
                            return Err(LoadError::unsupported(
                                1,
                                "registered TX assignment does not support chains",
                            ));
                        }
                        rest = &after[end + 1..];
                    }
                }
                reject_chain_assignment_providers(condition, variables)?;
            }
            _ => {}
        }
        Ok(())
    }
    for rule in &grouped {
        reject_chain_assignment_providers(&rule.condition, variables)?;
    }
    // Bind after action updates and phase defaults: only effective ordinary
    // TX actions are admitted. The prototype deliberately supports a whole
    // scalar RHS and static destination, not provider collections or templates.
    for rule in &mut grouped {
        for action in &rule.actions {
            let RuleAction::SetVar { expression } = action else {
                continue;
            };
            let Ok(text) = std::str::from_utf8(expression) else {
                continue;
            };
            let Some(separator) = crate::action_list::assignment_separator(text)
                .ok()
                .flatten()
            else {
                continue;
            };
            let (destination, rhs) = (&text[..separator], &text[separator + 1..]);
            if !destination
                .get(..10)
                .is_some_and(|p| p.eq_ignore_ascii_case("setvar:TX."))
            {
                continue;
            }
            let mut target = destination;
            while let Some(start) = target.find("%{") {
                let after = &target[start + 2..];
                let Some(end) = after.find('}') else { break };
                let family = after[..end].split([':', '.']).next().unwrap_or("");
                if variables.get(family).is_some() {
                    return Err(LoadError::unsupported(
                        1,
                        "registered assignment destination macros are unsupported",
                    ));
                }
                target = &after[end + 1..];
            }
            let mut rest = rhs;
            while let Some(start) = rest.find("%{") {
                let after = &rest[start + 2..];
                let Some(end) = after.find('}') else { break };
                let selector = &after[..end];
                let family = selector.split([':', '.']).next().unwrap_or("");
                if let Some(provider) = variables.get(family) {
                    let selected_key = selector.strip_prefix(&format!("{family}:"));
                    if rhs != format!("%{{{selector}}}")
                        || (selector != family
                            && !selected_key.is_some_and(|key| {
                                !key.is_empty() && !key.contains(['%', '{', '}', ':'])
                            }))
                        || destination.contains("%{")
                        || matches!(rule.condition, RuleCondition::All(_))
                    {
                        return Err(LoadError::unsupported(
                            1,
                            "registered TX assignment requires a whole RHS, static destination and non-chain rule",
                        ));
                    }
                    rule.assignment_variables
                        .insert(family.to_ascii_uppercase(), provider);
                }
                rest = &after[end + 1..];
            }
        }
    }
    for rule in &mut grouped {
        for text in [
            rule.message.as_ref(),
            rule.action_update_message.as_ref(),
            rule.action_update_logdata
                .as_ref()
                .or(rule.logdata.as_ref()),
        ]
        .into_iter()
        .flatten()
        {
            let mut rest = text.as_str();
            while let Some(start) = rest.find("%{") {
                let after = &rest[start + 2..];
                let Some(end) = after.find('}') else { break };
                let selector = &after[..end];
                if let Some(provider) = variables.get(selector) {
                    // Chain lowering has already selected the retained starter
                    // template using native inheritance precedence. Keep its
                    // provider bound to that template; execution expands it
                    // only after the whole chain succeeds.
                    rule.logdata_variables
                        .insert(selector.to_ascii_uppercase(), provider);
                } else if let Some((base, _)) = selector.split_once([':', '.'])
                    && let Some(provider) = variables.get(base)
                {
                    // Preserve prior compile-time admission for registered keyed forms;
                    // runtime reports the unsupported consumer shape explicitly.
                    rule.logdata_variables
                        .insert(selector.to_ascii_uppercase(), provider);
                }
                rest = &after[end + 1..];
            }
        }
    }
    Ok(CompiledRules {
        // ModSecurity 3.0.17's public rules API starts in DetectionOnly when
        // SecRuleEngine is omitted; only an explicit On enables intervention.
        mode: mode.unwrap_or(RuleEngineMode::DetectionOnly),
        mode_was_configured: mode.is_some(),
        audit_control_active,
        rules: grouped,
        debug_removed_rules,
        rule_lines: retained_rule_lines,
        component_signatures,
        declaration_lines,
    })
}

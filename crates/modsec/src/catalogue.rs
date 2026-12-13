//! SecLang symbol validation against the ModSecurity 3.0.17 catalogue.
//!
//! This module validates typed AST fields only; generic configuration
//! directives are intentionally outside its scope.
use crate::{
    ast::{DirectiveKind, RuleSetAst},
    error::{EngineError, ErrorKind, Result},
    registry::Registry,
};

const VARIABLES: &[&str] = &[
    "ARGS_COMBINED_SIZE",
    "ARGS_GET_NAMES",
    "ARGS_NAMES",
    "ARGS_POST_NAMES",
    "AUTH_TYPE",
    "FILES_COMBINED_SIZE",
    "FILES_TMPNAMES",
    "FULL_REQUEST",
    "FULL_REQUEST_LENGTH",
    "GLOBAL",
    "INBOUND_DATA_ERROR",
    "MATCHED_VAR",
    "MATCHED_VAR_NAME",
    "MSC_PCRE_ERROR",
    "MSC_PCRE_LIMITS_EXCEEDED",
    "MULTIPART_BOUNDARY_QUOTED",
    "MULTIPART_BOUNDARY_WHITESPACE",
    "MULTIPART_CRLF_LF_LINES",
    "MULTIPART_DATA_AFTER",
    "MULTIPART_DATA_BEFORE",
    "MULTIPART_DUPLICATE_PART_HEADER",
    "MULTIPART_FILE_LIMIT_EXCEEDED",
    "MULTIPART_FILENAME",
    "MULTIPART_FILENAME_CHARSET",
    "MULTIPART_FILENAME_LANGUAGE",
    "MULTIPART_HEADER_FOLDING",
    "MULTIPART_INVALID_HEADER_FOLDING",
    "MULTIPART_INVALID_PART",
    "MULTIPART_INVALID_QUOTING",
    "MULTIPART_LF_LINE",
    "MULTIPART_MISSING_SEMICOLON",
    "MULTIPART_SEMICOLON_MISSING",
    "MULTIPART_NAME",
    "MULTIPART_STRICT_ERROR",
    "MULTIPART_UNMATCHED_BOUNDARY",
    "OUTBOUND_DATA_ERROR",
    "PATH_INFO",
    "QUERY_STRING",
    "REMOTE_ADDR",
    "REMOTE_HOST",
    "REMOTE_PORT",
    "REQBODY_ERROR",
    "REQBODY_ERROR_MSG",
    "REQBODY_PROCESSOR_ERROR",
    "REQBODY_PROCESSOR_ERROR_MSG",
    "REQBODY_PROCESSOR",
    "REQUEST_BASENAME",
    "REQUEST_BODY",
    "REQUEST_BODY_LENGTH",
    "REQUEST_FILENAME",
    "REQUEST_HEADERS_NAMES",
    "REQUEST_LINE",
    "REQUEST_METHOD",
    "REQUEST_PROTOCOL",
    "REQUEST_URI",
    "REQUEST_URI_RAW",
    "RESOURCE",
    "RESPONSE_BODY",
    "RESPONSE_CONTENT_LENGTH",
    "RESPONSE_CONTENT_TYPE",
    "RESPONSE_HEADERS_NAMES",
    "RESPONSE_PROTOCOL",
    "RESPONSE_STATUS",
    "SERVER_ADDR",
    "SERVER_NAME",
    "SERVER_PORT",
    "SESSIONID",
    "UNIQUE_ID",
    "URLENCODED_ERROR",
    "USERID",
    "ARGS",
    "ARGS_POST",
    "ARGS_GET",
    "FILES_SIZES",
    "FILES_NAMES",
    "FILES_TMP_CONTENT",
    "MATCHED_VARS_NAMES",
    "MATCHED_VARS",
    "FILES",
    "REQUEST_COOKIES",
    "REQUEST_HEADERS",
    "RESPONSE_HEADERS",
    "GEO",
    "REQUEST_COOKIES_NAMES",
    "MULTIPART_PART_HEADERS",
    "RULE",
    "SESSION",
    "IP",
    "USER",
    "STATUS",
    "STATUS_LINE",
    "TX",
    "WEBAPPID",
    "MODSEC_BUILD",
    "DURATION",
    "ENV",
    "HIGHEST_SEVERITY",
    "REMOTE_USER",
    "TIME",
    "TIME_DAY",
    "TIME_EPOCH",
    "TIME_HOUR",
    "TIME_MIN",
    "TIME_MON",
    "TIME_SEC",
    "TIME_WDAY",
    "TIME_YEAR",
    "XML",
];
const OPERATORS: &[&str] = &[
    "beginsWith",
    "contains",
    "containsWord",
    "detectSQLi",
    "detectXSS",
    "endsWith",
    "eq",
    "fuzzyHash",
    "ge",
    "geoLookup",
    "gt",
    "inspectFile",
    "ipMatchF",
    "ipMatchFromFile",
    "ipMatch",
    "le",
    "lt",
    "pmf",
    "pmFromFile",
    "pm",
    "rbl",
    "rx",
    "rxGlobal",
    "streq",
    "strmatch",
    "unconditionalMatch",
    "validateByteRange",
    "validateDTD",
    "validateSchema",
    "validateUrlEncoding",
    "validateUtf8Encoding",
    "verifyCC",
    "verifyCPF",
    "verifySSN",
    "verifySVNR",
    "within",
];
const TRANSFORMS: &[&str] = &[
    "base64Encode",
    "base64Decode",
    "base64DecodeExt",
    "cmdLine",
    "compressWhitespace",
    "escapeSeqDecode",
    "cssDecode",
    "hexEncode",
    "hexDecode",
    "htmlEntityDecode",
    "jsDecode",
    "length",
    "lowercase",
    "md5",
    "none",
    "normalisePath",
    "normalizePath",
    "normalisePathWin",
    "normalizePathWin",
    "parityEven7bit",
    "parityOdd7bit",
    "parityZero7bit",
    "removeComments",
    "removeCommentsChar",
    "removeNulls",
    "removeWhitespace",
    "replaceComments",
    "replaceNulls",
    "sha1",
    "sqlHexDecode",
    "trim",
    "trimLeft",
    "trimRight",
    "uppercase",
    "urlEncode",
    "urlDecode",
    "urlDecodeUni",
    "utf8toUnicode",
];
const ACTIONS: &[&str] = &[
    "accuracy",
    "allow",
    "auditlog",
    "block",
    "capture",
    "chain",
    "ctl",
    "ctl:auditEngine",
    "ctl:auditLogParts",
    "ctl:requestBodyProcessor=JSON",
    "ctl:requestBodyProcessor=XML",
    "ctl:requestBodyProcessor=URLENCODED",
    "ctl:forceRequestBodyVariable",
    "ctl:parseXmlIntoArgs",
    "ctl:requestBodyAccess",
    "ctl:ruleEngine",
    "ctl:ruleRemoveByTag",
    "ctl:ruleRemoveById",
    "ctl:ruleRemoveTargetById",
    "ctl:ruleRemoveTargetByTag",
    "deny",
    "drop",
    "exec",
    "expirevar",
    "id",
    "initcol",
    "logdata",
    "log",
    "maturity",
    "msg",
    "multiMatch",
    "noauditlog",
    "nolog",
    "pass",
    "phase",
    "redirect",
    "rev",
    "setenv",
    "setrsc",
    "setsid",
    "setuid",
    "setvar",
    "severity",
    "skipAfter",
    "skip",
    "status",
    "tag",
    "ver",
    "xmlns            ",
];

fn fail(category: &str, name: &[u8], span: crate::source::Span) -> EngineError {
    EngineError::new(
        ErrorKind::Compile,
        format!(
            "unknown or unsupported {category}: {}",
            String::from_utf8_lossy(name)
        ),
    )
    .at(span)
}
fn listed(values: &[&str], name: &[u8]) -> bool {
    values
        .iter()
        .any(|v| v.as_bytes().eq_ignore_ascii_case(name))
}
fn known_variable(name: &[u8], registry: &Registry) -> bool {
    let counter = name.strip_prefix(b"&").unwrap_or(name);
    listed(VARIABLES, counter)
        || std::str::from_utf8(counter)
            .ok()
            .is_some_and(|name| registry.variable(name).is_some())
}

/// Validates all SecRule/SecAction/default-action symbols in an existing AST.
pub fn validate(ast: &RuleSetAst, registry: &Registry) -> Result<()> {
    for directive in &ast.directives {
        match &directive.kind {
            DirectiveKind::SecRule(rule) => {
                for target in &rule.targets {
                    if !known_variable(&target.variable, registry) {
                        return Err(fail("variable", &target.variable, target.span));
                    }
                }
                let op = rule
                    .operator
                    .name
                    .strip_prefix(b"!")
                    .unwrap_or(&rule.operator.name);
                let op = op.strip_prefix(b"@").unwrap_or(op);
                if !listed(OPERATORS, op)
                    && !registry
                        .operator(std::str::from_utf8(op).unwrap_or_default())
                        .is_some()
                {
                    return Err(fail("operator", &rule.operator.name, rule.operator.span));
                }
                validate_actions(&rule.actions.actions, registry)?;
            }
            DirectiveKind::SecAction(list) | DirectiveKind::SecDefaultAction(list) => {
                validate_actions(&list.actions, registry)?
            }
            DirectiveKind::SecRuleUpdateActionById { actions, .. } => {
                validate_actions(&actions.actions, registry)?
            }
            DirectiveKind::SecRuleUpdateTargetById { targets, .. } => {
                for target in targets {
                    if !known_variable(&target.variable, registry) {
                        return Err(fail("variable", &target.variable, target.span));
                    }
                }
            }
            DirectiveKind::SecMarker(_) | DirectiveKind::Generic { .. } => {}
        }
    }
    Ok(())
}
fn validate_actions(actions: &[crate::ast::Action], registry: &Registry) -> Result<()> {
    for action in actions {
        let name = action.name.as_slice();
        if !name.eq_ignore_ascii_case(b"t")
            && !listed(ACTIONS, name)
            && registry
                .action(std::str::from_utf8(name).unwrap_or_default())
                .is_none()
        {
            return Err(fail("action", name, action.span));
        }
        if name.eq_ignore_ascii_case(b"t")
            && let Some(value) = &action.value
        {
            let value = value.strip_prefix(b"t:").unwrap_or(value);
            if !listed(TRANSFORMS, value)
                && registry
                    .transformation(std::str::from_utf8(value).unwrap_or_default())
                    .is_none()
            {
                return Err(fail("transformation", value, action.span));
            }
        }
        if name.eq_ignore_ascii_case(b"ctl") {
            let value = action.value.as_deref().unwrap_or_default();
            let sub = value
                .split(|b| matches!(b, b':' | b'='))
                .next()
                .unwrap_or_default();
            if ![
                b"ruleEngine".as_slice(),
                b"auditEngine",
                b"auditLogParts",
                b"parseXmlIntoArgs",
                b"ruleRemoveById",
                b"ruleRemoveByMsg",
                b"ruleRemoveByTag",
                b"ruleRemoveTargetById",
                b"ruleRemoveTargetByTag",
                b"requestBodyProcessor",
                b"requestBodyAccess",
                b"forceRequestBodyVariable",
            ]
            .iter()
            .any(|v| v.eq_ignore_ascii_case(sub))
            {
                return Err(fail("ctl sub-action", sub, action.span));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ast::{Action, ActionList, Directive, Operator, Rule, Target},
        source::Span,
    };
    fn span() -> Span {
        Span::new(1, 4, 8)
    }
    fn ast(variable: &[u8], op: &[u8], actions: Vec<Action>) -> RuleSetAst {
        RuleSetAst {
            directives: vec![Directive {
                span: span(),
                kind: DirectiveKind::SecRule(Rule {
                    targets: vec![Target {
                        negated: false,
                        variable: variable.into(),
                        selector: Some(b"x".into()),
                        span: span(),
                    }],
                    operator: Operator {
                        negated: false,
                        name: op.into(),
                        argument: None,
                        span: span(),
                    },
                    actions: ActionList {
                        actions,
                        span: span(),
                    },
                    chain: false,
                }),
            }],
        }
    }
    #[test]
    fn rejects_unknown_symbols_with_location() {
        let err = validate(&ast(b"ARGS", b"unknown", vec![]), &Registry::default()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Compile);
        assert_eq!(err.span, Some(span()));
        assert!(validate(&ast(b"NO_SUCH_VAR", b"rx", vec![]), &Registry::default()).is_err());
        assert!(
            validate(
                &ast(
                    b"ARGS",
                    b"rx",
                    vec![Action {
                        name: b"t".into(),
                        value: Some(b"nope".into()),
                        span: span()
                    }]
                ),
                &Registry::default()
            )
            .is_err()
        );
    }

    #[test]
    fn accepts_registry_names_and_checks_action_names_at_their_spans() {
        use crate::registry::RegistryBuilder;
        struct Variable;
        impl crate::extension::VariableFactory for Variable {
            fn compile(
                &self,
                _: &[u8],
            ) -> std::result::Result<
                Box<dyn crate::extension::Variable>,
                crate::extension::ExtensionError,
            > {
                Ok(Box::new(Variable))
            }
        }
        impl crate::extension::Variable for Variable {
            fn resolve<'a>(
                &'a self,
                _: &'a dyn crate::extension::ReadContext,
                _: &[u8],
                _: &mut dyn FnMut(crate::extension::VariableValue<'a>),
            ) -> std::result::Result<(), crate::extension::ExtensionError> {
                Ok(())
            }
        }
        let mut builder = RegistryBuilder::new();
        builder.variable("CUSTOM", Variable).unwrap();
        let registry = builder.build();
        assert!(validate(&ast(b"CUSTOM", b"rx", vec![]), &registry).is_ok());
        let error = validate(
            &ast(
                b"ARGS",
                b"rx",
                vec![Action {
                    name: b"notAnAction".to_vec(),
                    value: None,
                    span: span(),
                }],
            ),
            &Registry::default(),
        )
        .unwrap_err();
        assert_eq!(error.span, Some(span()));
        assert!(error.to_string().contains("action"));
    }

    #[test]
    fn validates_ctl_subactions_and_keeps_selectors_opaque() {
        let valid = [
            b"ruleRemoveById:1".as_slice(),
            b"ruleRemoveByTag:x",
            b"auditEngine=off",
            b"auditLogParts=+E",
            b"parseXmlIntoArgs=on",
            b"requestBodyProcessor=JSON",
        ];
        for value in valid {
            assert!(
                validate(
                    &ast(
                        b"REQUEST_HEADERS",
                        b"rx",
                        vec![Action {
                            name: b"ctl".to_vec(),
                            value: Some(value.to_vec()),
                            span: span(),
                        }]
                    ),
                    &Registry::default()
                )
                .is_ok(),
                "{value:?}"
            );
        }
        let error = validate(
            &ast(
                b"ARGS",
                b"rx",
                vec![Action {
                    name: b"ctl".to_vec(),
                    value: Some(b"unknown:x".to_vec()),
                    span: span(),
                }],
            ),
            &Registry::default(),
        )
        .unwrap_err();
        assert!(error.to_string().contains("ctl sub-action"));
    }
}

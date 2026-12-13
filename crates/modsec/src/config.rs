//! Global SecLang settings recognized by ModSecurity 3.0.17.
//!
//! This module validates configuration syntax without performing filesystem or
//! host integration. Resource-valued settings are retained for later resolution.
use std::collections::BTreeMap;

use crate::{
    ast::{Directive, DirectiveKind},
    error::{EngineError, ErrorKind, Result},
};

/// Validated global settings, keyed by their case-insensitive directive name.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Config {
    /// Product signatures, retained in configuration order for the audit log.
    pub components: Vec<Vec<u8>>,
    /// Last accepted argument list for each setting, in source order semantics.
    pub values: BTreeMap<String, Vec<Vec<u8>>>,
}

impl Config {
    /// Consumes a recognized global configuration directive.
    ///
    /// Returns `false` for rule directives and names owned by other modules.
    /// Resource paths are stored verbatim; this method performs no I/O.
    pub fn apply(&mut self, directive: &Directive) -> Result<bool> {
        let DirectiveKind::Generic { name, arguments } = &directive.kind else {
            return Ok(false);
        };
        let key = String::from_utf8_lossy(name).to_ascii_lowercase();
        let args: Vec<Vec<u8>> = arguments.iter().map(|a| a.cooked.clone()).collect();
        let (min, max) = match key.as_str() {
            "secrequestbodyaccess"
            | "secresponsebodyaccess"
            | "secrequestbodyjsondepthlimit"
            | "secargumentslimit"
            | "secrequestbodylimit"
            | "secrequestbodynofileslimit"
            | "secresponsebodylimit"
            | "secrequestbodylimitaction"
            | "secresponsebodylimitaction"
            | "secresponsebodymimetype"
            | "secresponsebodymime"
            | "seccookieformat"
            | "seccookiev2cookie"
            | "secargumentseparator"
            | "secpcrematchlimit"
            | "secpcrematchlimitrecursion"
            | "secauditengine"
            | "secauditlog"
            | "secauditlog2"
            | "secauditlogparts"
            | "secauditlogtype"
            | "secauditlogformat"
            | "secauditlogstoragedir"
            | "secauditlogdir"
            | "secauditlogfilemode"
            | "secauditlogdirmode"
            | "secdebuglog"
            | "secdebugloglevel"
            | "seccomponentsignature"
            | "secwebappid"
            | "secconnengine"
            | "secmarker" => (1, 1),
            // Valid accepted no-op settings in this release; deliberately not interpreted.
            "secgeolookupdb" | "secdatadir" | "secunicodemapfile" => (1, 1),
            // These parser productions take no argument and have external effects in the host.
            "secrequestbodyinmemorylimit" => {
                return Err(bad(
                    directive,
                    "SecRequestBodyInMemoryLimit is unsupported in ModSecurity 3",
                ));
            }
            _ => return Ok(false),
        };
        if args.len() < min || args.len() > max {
            return Err(bad(directive, "wrong number of configuration arguments"));
        }
        let value = args.first().map(Vec::as_slice).unwrap_or_default();
        let valid = match key.as_str() {
            "secrequestbodyaccess" | "secresponsebodyaccess" => one_of(value, &[b"on", b"off"]),
            "secauditengine" => one_of(value, &[b"on", b"off", b"relevantonly"]),
            "secrequestbodylimitaction" | "secresponsebodylimitaction" => {
                one_of(value, &[b"reject", b"processpartial"])
            }
            "secresponsebodymimetype" | "secresponsebodymime" => true,
            "secconnengine" => value.eq_ignore_ascii_case(b"off"),
            "secargumentseparator" => value.len() == 1,
            "seccookieformat" => one_of(value, &[b"0", b"1", b"2"]),
            "secpcrematchlimit"
            | "secpcrematchlimitrecursion"
            | "secargumentslimit"
            | "secrequestbodyjsondepthlimit"
            | "secrequestbodylimit"
            | "secrequestbodynofileslimit"
            | "secresponsebodylimit"
            | "secdebugloglevel" => number(value),
            "secauditlogparts" => value.iter().all(|b| b.is_ascii_alphanumeric()),
            _ => true,
        };
        if !valid {
            return Err(bad(directive, "invalid configuration value"));
        }
        if key == "seccomponentsignature" {
            self.components.push(value.to_vec());
        }
        self.values.insert(key, args);
        Ok(true)
    }
}

fn one_of(value: &[u8], choices: &[&[u8]]) -> bool {
    choices.iter().any(|c| value.eq_ignore_ascii_case(c))
}
fn number(value: &[u8]) -> bool {
    !value.is_empty() && value.iter().all(u8::is_ascii_digit)
}
fn bad(directive: &Directive, message: &str) -> EngineError {
    EngineError::new(ErrorKind::Directive, message).at(directive.span)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seclang;
    #[test]
    fn applies_parsed_settings_and_rejects_bad_values() {
        let ast = seclang::parse(0, b"SecRequestBodyAccess On\nSecRequestBodyLimit 131072\nSecAuditEngine RelevantOnly\nSecRule A \"x\" \"id:1\"\n").unwrap();
        let mut config = Config::default();
        for d in &ast.directives[..3] {
            assert!(config.apply(d).unwrap());
        }
        assert_eq!(config.values["secrequestbodylimit"][0], b"131072");
        assert!(!config.apply(&ast.directives[3]).unwrap());
        let bad = seclang::parse(0, b"SecRequestBodyAccess maybe\n").unwrap();
        assert_eq!(
            config.apply(&bad.directives[0]).unwrap_err().kind,
            ErrorKind::Directive
        );
    }
    #[test]
    fn rejects_unsupported_in_memory_limit() {
        let ast = seclang::parse(0, b"SecRequestBodyInMemoryLimit 1000\n").unwrap();
        assert!(Config::default().apply(&ast.directives[0]).is_err());
    }
}

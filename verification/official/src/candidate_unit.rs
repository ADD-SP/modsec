//! Scratch-side adapter for invoking the candidate's public unit primitives.
//! Build against the separately supplied candidate checkout; this file is not
//! linked into or distributed with the candidate engine.
use modsec::builtins::{
    operator::{identity, lists::Lists, predicate},
    transformation::Transform,
};
use modsec_pcre2::{CompiledRegex, MatchOptions};
use serde_json::{Value, json};
use std::io::{self, BufRead};
use std::path::Path;

fn run(row: &Value, fixture_root: Option<&Path>) -> Value {
    // Imported official cases wrap the authorized UnitInvocation in a unit field.
    let invocation = row.get("unit").unwrap_or(row);
    let input = invocation.get("input").unwrap_or(&Value::Null);
    let Some(array) = input.get("bytes").and_then(Value::as_array) else {
        return execution_error("input.bytes must be an array of byte values");
    };
    let mut bytes = Vec::with_capacity(array.len());
    for byte in array {
        let Some(value) = byte.as_u64().and_then(|n| u8::try_from(n).ok()) else {
            return execution_error("input.bytes contains a value outside 0..=255");
        };
        bytes.push(value);
    }
    if invocation.get("invoke").and_then(Value::as_bool) == Some(false) {
        return json!({"status":"not_invoked","errors":[],"provenance":{"adapter":"candidate_unit","api":"public builtins"}});
    }
    let resource_requested = invocation
        .get("resources")
        .is_some_and(|value| !value.is_null());
    if invocation
        .get("flags")
        .and_then(|value| value.get("libinjection_override"))
        .is_some_and(|value| !value.is_null())
    {
        return json!({"status":"unsupported","errors":[{"display":"test-only libinjection override is unavailable through the public builtins API"}],"provenance":{"adapter":"candidate_unit","flags_supported":false}});
    }
    let capture_requested = invocation
        .get("capture")
        .and_then(Value::as_u64)
        .unwrap_or(0)
        != 0;
    let name = invocation
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .as_bytes();
    let param = invocation
        .get("param")
        .and_then(Value::as_str)
        .unwrap_or("")
        .as_bytes();
    let (ret, output, errors, capture_supported) =
        match invocation.get("mode").and_then(Value::as_str) {
            Some("transformation") => match Transform::parse(name) {
                Some(transform) => {
                    let mut output = bytes;
                    let ret = transform.apply(&mut output, None);
                    (Some(ret), Some(output), Vec::<String>::new(), false)
                }
                None => (None, None, vec!["unknown transformation".into()], false),
            },
            Some("operator")
                if name.eq_ignore_ascii_case(b"rx")
                    || name.eq_ignore_ascii_case(b"rxGlobal")
                    || name.eq_ignore_ascii_case(b"@rx")
                    || name.eq_ignore_ascii_case(b"@rxGlobal") =>
            {
                match CompiledRegex::compile(param, Default::default()) {
                    Ok(regex) => match regex.captures(
                        &bytes,
                        MatchOptions {
                            global: name.eq_ignore_ascii_case(b"rxGlobal")
                                || name.eq_ignore_ascii_case(b"@rxGlobal"),
                            ..Default::default()
                        },
                    ) {
                        Ok(captures) => {
                            let matched = captures.iter().any(|capture| capture.group == 0);
                            let capture = captures
                                .iter()
                                .find(|capture| capture.group == 0)
                                .and_then(|c| bytes.get(c.range.clone()).map(<[u8]>::to_vec));
                            (
                                Some(matched),
                                capture,
                                Vec::<String>::new(),
                                capture_requested,
                            )
                        }
                        Err(error) => (None, None, vec![error.to_string()], false),
                    },
                    Err(error) => (None, None, vec![error.to_string()], false),
                }
            }
            Some("operator") => match predicate::parse(name, param) {
                Ok(Some(predicate)) => {
                    let result = predicate::evaluate(&predicate, &bytes);
                    let captured = result.offset.zip(result.length).and_then(|(start, len)| {
                        bytes
                            .get(start..start.checked_add(len)?)
                            .map(<[u8]>::to_vec)
                    });
                    let capture_supported = result.offset.is_some() && captured.is_some();
                    (
                        Some(result.matched),
                        captured,
                        Vec::<String>::new(),
                        capture_supported,
                    )
                }
                Ok(None) => match Lists::parse(name, param) {
                    Ok(Some(Lists::PmFromFile(_))) => match resolve_local_list(param, fixture_root) {
                        Ok(resolved) => {
                            let matched = resolved.is_match(&bytes);
                            let capture = resolved.capture(&bytes);
                            (Some(matched), capture, Vec::<String>::new(), true)
                        }
                        Err(error) => (None, None, vec![error], false),
                    },
                    Ok(Some(list)) => {
                        let matched = list.is_match(&bytes);
                        let capture = list.capture(&bytes);
                        let capture_supported = matches!(list, Lists::Pm(_));
                        (
                            Some(matched),
                            capture,
                            Vec::<String>::new(),
                            capture_supported,
                        )
                    }
                    Ok(None)
                        if [
                            b"verifyCC".as_slice(),
                            b"verifySSN",
                            b"verifyCPF",
                            b"verifySVNR",
                        ]
                        .iter()
                        .any(|n| name.eq_ignore_ascii_case(n)) =>
                    {
                        match identity::evaluate(name, param, &bytes) {
                            Ok(result) => (
                                Some(result.matched),
                                result.capture,
                                Vec::<String>::new(),
                                true,
                            ),
                            Err(error) => (None, None, vec![error.to_string()], false),
                        }
                    }
                    Ok(None) => (
                        None,
                        None,
                        vec!["operator not implemented by candidate unit API".into()],
                        false,
                    ),
                    Err(error) => (None, None, vec![error.to_string()], false),
                },
                Err(error) => (None, None, vec![error.to_string()], false),
            },
            Some("list") => match Lists::parse(name, param) {
                Ok(Some(Lists::PmFromFile(_))) => match resolve_local_list(param, fixture_root) {
                    Ok(resolved) => (
                        Some(resolved.is_match(&bytes)),
                        resolved.capture(&bytes),
                        Vec::<String>::new(),
                        true,
                    ),
                    Err(error) => (None, None, vec![error], false),
                },
                Ok(Some(list)) => {
                    let matched = list.is_match(&bytes);
                    let capture = list.capture(&bytes);
                    (Some(matched), capture, Vec::<String>::new(), true)
                }
                Ok(None) => (
                    None,
                    None,
                    vec!["list operator not implemented by candidate public API".into()],
                    false,
                ),
                Err(error) => (None, None, vec![error.to_string()], false),
            },
            Some("identity") => match identity::evaluate(name, param, &bytes) {
                Ok(result) => (
                    Some(result.matched),
                    result.capture,
                    Vec::<String>::new(),
                    true,
                ),
                Err(error) => (None, None, vec![error.to_string()], false),
            },
            _ => (None, None, vec!["unsupported unit mode".into()], false),
        };
    let output = if invocation.get("mode").and_then(Value::as_str) == Some("operator")
        && !capture_requested
    {
        None
    } else {
        output
    };
    let mut unsupported_fields = Vec::new();
    let mut unsupported_reasons = serde_json::Map::new();
    if resource_requested
        && !name.eq_ignore_ascii_case(b"pmFromFile")
        && !name.eq_ignore_ascii_case(b"@pmFromFile")
        && !name.eq_ignore_ascii_case(b"pmf")
        && !name.eq_ignore_ascii_case(b"@pmf")
    {
        unsupported_fields.push("ret");
        unsupported_reasons.insert(
            "ret".into(),
            json!("resource-dependent behavior is not exposed by this public operator"),
        );
    }
    if capture_requested && !capture_supported {
        unsupported_fields.push("output");
    }
    let partial = !unsupported_fields.is_empty();
    // Classification follows the public API's dispatch catalogue, never the
    // parser's error text: a recognized operator with a bad parameter is an
    // execution error, while an unrecognized operator was not executed.
    let unsupported_operator =
        invocation.get("mode").and_then(Value::as_str) == Some("operator") && !known_operator(name);
    let mut observation = json!({"status":if unsupported_operator {"unsupported"} else if !errors.is_empty(){"execution_error"}else if partial{"partial"}else{"observed"},"errors":errors,"unsupported_fields":unsupported_fields,"unsupported_reasons":unsupported_reasons,"provenance":{"adapter":"candidate_unit","api":"public builtins","resources_supported":false,"resource_requested":resource_requested,"flags_supported":false,"capture_supported":capture_supported,"capture_requested":capture_requested}});
    if let Some(value) = ret {
        observation["ret"] = json!(value);
    }
    if let Some(value) = output {
        observation["output"] = json!(value);
    }
    observation
}

fn known_operator(name: &[u8]) -> bool {
    [
        b"eq".as_slice(),
        b"gt",
        b"ge",
        b"lt",
        b"le",
        b"contains",
        b"beginswith",
        b"endswith",
        b"containsword",
        b"within",
        b"strmatch",
        b"streq",
        b"validatebyterange",
        b"validateurlencoding",
        b"validateutf8encoding",
        b"unconditionalmatch",
        b"nomatch",
        b"detectsqli",
        b"detectxss",
        b"rx",
        b"rxglobal",
        b"@rx",
        b"@rxglobal",
        b"pm",
        b"@pm",
        b"ipmatch",
        b"@ipmatch",
        b"pmfromfile",
        b"@pmfromfile",
        b"pmf",
        b"@pmf",
        b"ipmatchfromfile",
        b"@ipmatchfromfile",
        b"ipmatchf",
        b"@ipmatchf",
        b"verifycc",
        b"verifyssn",
        b"verifycpf",
        b"verifysvnr",
    ]
    .iter()
    .any(|candidate| name.eq_ignore_ascii_case(candidate))
}

fn resolve_local_list(parameter: &[u8], fixture_root: Option<&Path>) -> Result<Lists, String> {
    let root = fixture_root
        .map(Path::to_path_buf)
        .ok_or_else(|| "fixture root is not configured".to_owned())?;
    let root = root
        .canonicalize()
        .map_err(|e| format!("cannot resolve fixture root {}: {e}", root.display()))?;
    let relative = Path::new(
        std::str::from_utf8(parameter)
            .map_err(|e| format!("pmFromFile parameter is not UTF-8: {e}"))?
            .trim(),
    );
    if relative.is_absolute() {
        return Err("absolute pmFromFile paths are outside the fixture root".into());
    }
    let candidate = root.join(relative);
    let canonical = candidate.canonicalize().map_err(|e| {
        format!(
            "cannot resolve pmFromFile resource {}: {e}",
            candidate.display()
        )
    })?;
    if !canonical.starts_with(&root) {
        return Err("pmFromFile resource escapes the fixture root".into());
    }
    if canonical.strip_prefix(&root).is_err() {
        return Err("pmFromFile resource escapes the fixture root".into());
    }
    let canonical_text = canonical
        .to_str()
        .ok_or_else(|| "canonical pmFromFile path is not UTF-8".to_owned())?;
    let canonical_list = Lists::parse(b"@pmFromFile", canonical_text.as_bytes())
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "pmFromFile parser returned no operator".to_owned())?;
    canonical_list.resolve(&root).map_err(|e| e.to_string())
}

fn execution_error(message: &str) -> Value {
    json!({"status":"execution_error","errors":[{"display":message}],"provenance":{"adapter":"candidate_unit"}})
}

fn process_line(line: &str, line_number: usize, fixture_root: Option<&Path>) -> Value {
    let result = std::panic::catch_unwind(|| {
        serde_json::from_str::<Value>(line).map(|row| {
            let observation = run(&row, fixture_root);
            (row, observation)
        })
    });
    match result {
        Ok(Ok((case, observation))) => json!({"line":line_number,"case":case,"side":"implementation","observation":observation}),
        Ok(Err(error)) => json!({"line":line_number,"case":Value::Null,"side":"implementation","observation":execution_error(&error.to_string())}),
        Err(_) => json!({"line":line_number,"case":Value::Null,"side":"implementation","observation":execution_error("candidate invocation panicked")}),
    }
}

fn main() {
    let fixture_root = std::env::var_os("CANDIDATE_UNIT_FIXTURE_ROOT").map(std::path::PathBuf::from);
    for (line_index, line_result) in io::stdin().lock().lines().enumerate() {
            let line = match line_result {
                Ok(line) => line,
                Err(error) => {
                    eprintln!("stdin line {}: read error: {error}", line_index + 1);
                    break;
                }
            };
        println!("{}", process_line(&line, line_index + 1, fixture_root.as_deref()));
    }
}

#[cfg(test)]
mod tests {
    use super::{process_line, run};
    fn run_test(value: &serde_json::Value) -> serde_json::Value { run(value, None) }
    use serde_json::json;

    #[test]
    fn malformed_json_does_not_hide_later_valid_unit_record() {
        let bad = process_line("{broken", 1, None);
        assert_eq!(bad["observation"]["status"], "execution_error");
        let valid = process_line(
            r#"{"id":"unit-42","unit":{"mode":"transformation","name":"lowercase","input":{"bytes":[65]},"invoke":true}}"#,
            2,
            None,
        );
        assert_eq!(valid["case"]["id"], "unit-42");
        assert_eq!(valid["observation"]["status"], "observed");
        assert_eq!(valid["observation"]["output"], json!([97]));
    }

    #[test]
    fn invokes_transformation_on_exact_byte_array() {
        let result = run_test(
            &json!({"mode":"transformation","name":"lowercase","param":"",
            "input":{"bytes":[65,0,66]},"invoke":true}),
        );
        assert_eq!(result["ret"], true);
        assert_eq!(result["output"], json!([97, 0, 98]));
        assert_eq!(result["status"], "observed");
    }

    #[test]
    fn invokes_predicate_without_inventing_output() {
        let result = run_test(
            &json!({"mode":"operator","name":"contains","param":"needle",
            "input":{"bytes":b"a needle".to_vec()},"invoke":true}),
        );
        assert_eq!(result["ret"], true);
        assert!(result.get("output").is_none());
    }

    #[test]
    fn classifies_operator_dispatch_separately_from_parameter_errors() {
        let success = run_test(&json!({"mode":"operator","name":"contains","param":"x",
            "input":{"bytes":[120]},"invoke":true}));
        assert_eq!(success["status"], "observed");
        assert_eq!(success["ret"], true);

        let malformed = run_test(
            &json!({"mode":"operator","name":"validateByteRange","param":"bad",
            "input":{"bytes":[120]},"invoke":true}),
        );
        assert_eq!(malformed["status"], "execution_error");
        assert!(!malformed["errors"].as_array().unwrap().is_empty());

        let unknown = run_test(
            &json!({"mode":"operator","name":"notAnOperator","param":"x",
            "input":{"bytes":[120]},"invoke":true}),
        );
        assert_eq!(unknown["status"], "unsupported");
        assert!(unknown.get("ret").is_none());
    }

    #[test]
    fn rejects_malformed_bytes_and_honors_invoke_flag() {
        let malformed = run_test(&json!({"mode":"transformation","name":"lowercase",
            "input":{"bytes":[256]},"invoke":true}));
        assert_eq!(malformed["status"], "execution_error");
        let skipped = run_test(&json!({"mode":"transformation","name":"lowercase",
            "input":{"bytes":[]},"invoke":false}));
        assert_eq!(skipped["status"], "not_invoked");
    }

    #[test]
    fn preserves_predicate_outcome_when_resource_context_is_unavailable() {
        let resource = run_test(&json!({"mode":"operator","name":"contains","param":"x",
            "input":{"bytes":[120]},"resources":{"path":"dictionary.txt"},"invoke":true}));
        assert_eq!(resource["status"], "partial");
        assert_eq!(resource["ret"], true);
        assert_eq!(resource["unsupported_fields"][0], "ret");
        let override_case = run_test(&json!({"mode":"operator","name":"detectSQLi","param":"",
            "input":{"bytes":[120]},"flags":{"libinjection_override":"error"},"invoke":true}));
        assert_eq!(override_case["status"], "unsupported");
        assert!(override_case.get("ret").is_none());
    }

    #[test]
    fn capture_requests_are_not_misreported_as_complete_observations() {
        let result = run_test(&json!({"mode":"operator","name":"contains","param":"x",
            "input":{"bytes":[120]},"capture":1,"invoke":true}));
        assert_eq!(result["status"], "observed");
        assert_eq!(result["ret"], true);
        assert_eq!(result["output"], json!([120]));
        assert_eq!(result["provenance"]["capture_supported"], true);
    }

    #[test]
    fn invokes_regex_using_public_pcre2_api_and_reports_capture_only_when_requested() {
        let result = run_test(&json!({"mode":"operator","name":"@rx","param":"(a)(b)",
            "input":{"bytes":[120,97,98,121]},"capture":1,"invoke":true}));
        assert_eq!(result["ret"], true);
        assert_eq!(result["output"], json!([97, 98]));
        let no_capture = run_test(&json!({"mode":"operator","name":"@rx","param":"a+",
            "input":{"bytes":[97]},"invoke":true}));
        assert_eq!(no_capture["ret"], true);
        assert!(no_capture.get("output").is_none());
    }

    #[test]
    fn official_regex_aliases_and_global_flag_are_exercised() {
        let rx = run_test(&json!({"mode":"operator","name":"@rx","param":"a",
            "input":{"bytes":[97,120,97]},"capture":1,"invoke":true}));
        let global = run_test(&json!({"mode":"operator","name":"@rxGlobal","param":"a",
            "input":{"bytes":[97,120,97]},"capture":1,"invoke":true}));
        let bare_rx = run_test(&json!({"mode":"operator","name":"rx","param":"a",
            "input":{"bytes":[97,120,97]},"capture":1,"invoke":true}));
        let bare_global = run_test(&json!({"mode":"operator","name":"rxGlobal","param":"a",
            "input":{"bytes":[97,120,97]},"capture":1,"invoke":true}));
        assert_eq!(rx["ret"], true);
        assert_eq!(global["ret"], true);
        assert_eq!(rx["output"], json!([97]));
        assert_eq!(global["output"], json!([97]));
        assert_eq!(bare_rx["ret"], true);
        assert_eq!(bare_global["ret"], true);
        assert_eq!(bare_rx["output"], json!([97]));
        assert_eq!(bare_global["output"], json!([97]));
    }

    #[test]
    fn invokes_svnr_identity_operator_through_public_api() {
        let result = run_test(
            &json!({"mode":"operator","name":"verifySVNR","param":"\\d+",
            "input":{"bytes":b"1000000003".to_vec()},"invoke":true}),
        );
        assert_eq!(result["status"], "observed");
        assert_eq!(result["ret"], true);

        let invalid = run_test(
            &json!({"mode":"operator","name":"verifySVNR","param":"\\d+",
            "input":{"bytes":b"1000000004".to_vec()},"invoke":true}),
        );
        assert_eq!(invalid["status"], "observed");
        assert_eq!(invalid["ret"], false);
    }

    #[test]
    fn invokes_public_list_and_identity_operators() {
        let phrases = run_test(&json!({"mode":"operator","name":"@pm","param":"alpha beta",
            "input":{"bytes":b"BETA".to_vec()},"capture":1,"invoke":true}));
        assert_eq!(phrases["status"], "observed");
        assert_eq!(phrases["ret"], true);
        assert_eq!(phrases["output"], json!(b"beta".to_vec()));

        let ip = run_test(
            &json!({"mode":"operator","name":"@ipMatch","param":"192.0.2.0/24",
            "input":{"bytes":b"192.0.2.9".to_vec()},"invoke":true}),
        );
        assert_eq!(ip["ret"], true);

        let identity = run_test(
            &json!({"mode":"operator","name":"verifyCC","param":"\\\\d+",
            "input":{"bytes":b"5484605089158216".to_vec()},"capture":1,"invoke":true}),
        );
        assert_eq!(identity["ret"], false);
        assert!(identity.get("output").is_none());
    }

    #[test]
    fn resolves_pm_from_file_within_fixture_root_and_rejects_escape() {
        let root =
            std::env::temp_dir().join(format!("official-adapter-fixture-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("lists")).expect("create isolated test fixture");
        std::fs::write(root.join("lists/phrases.txt"), b"needle\nother\n").expect("write fixture");
        let found = run(
            &json!({"mode":"operator","name":"@pmFromFile","param":"lists/phrases.txt","input":{"bytes":[120,110,101,101,100,108,101]},"invoke":true}),
            Some(&root),
        );
        assert_eq!(found["status"], "observed");
        assert_eq!(found["ret"], true);
        let escaped = run(
            &json!({"mode":"operator","name":"@pmFromFile","param":"../outside.txt","input":{"bytes":[]},"invoke":true}),
            Some(&root),
        );
        assert_eq!(escaped["status"], "execution_error");
        assert!(escaped["errors"][0].as_str().is_some());
        let missing = run(
            &json!({"mode":"operator","name":"@pmFromFile","param":"missing.txt","input":{"bytes":[]},"invoke":true}),
            Some(&root),
        );
        assert_eq!(missing["status"], "execution_error");
        let _ = std::fs::remove_dir_all(root);
    }
}

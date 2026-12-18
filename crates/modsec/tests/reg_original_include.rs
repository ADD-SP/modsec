//! Direct public-API reproduction for the upstream REG include fixture.
//! Run from the official harness cwd because its Include paths are cwd-relative.
use modsec::Engine;
use std::path::Path;

const OFFICIAL_TEST_ROOT: &str = "/opt/modsecurity-3.0.17/test";

#[test]
fn original_config_include_1_resolves_only_from_native_runner_cwd() {
    let root = Path::new(OFFICIAL_TEST_ROOT);
    assert!(root.join("test-cases/data/config_example2.txt").is_file());
    let source = "SecRuleEngine On\nInclude test-cases/data/config_example2.txt\nSecRule ARGS \"@contains test\" \"id:9,pass,t:trim\"\n";
    // Native test-suite.sh passes paths relative to /opt/.../test as cwd.
    // Keep the source virtual, but place its origin at that root so includes
    // retain the native runner's cwd-relative lookup semantics.
    let origin = root.join("config-include.json");

    let accepted = Engine.load_with_source_and_includes(source, &origin);
    assert!(
        accepted.is_ok(),
        "native-cwd include should load: {accepted:?}"
    );

    let wrong_cwd_origin = Path::new("/tmp").join("config-include.json");
    let rejected = Engine.load_with_source_and_includes(source, wrong_cwd_origin);
    assert!(
        rejected.is_err(),
        "fixture path must not be silently relocated"
    );
}

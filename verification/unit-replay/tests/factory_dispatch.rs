//! End-to-end known-answer controls for the verification-only factory route.
use std::io::Write;
use std::process::{Command, Stdio};

fn replay(input: &str) -> String {
    let binary = std::env::var_os("CARGO_BIN_EXE_modsec-unit-replay")
        .expect("Cargo supplies the factory-bridge binary path");
    let mut child = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn factory_names_reach_nonidentity_components_through_the_public_stream() {
    assert_eq!(
        replay(concat!(
            "id:lower\tfactory-transform-lowercase\t41707269636f54\n",
            "id:upper\tfactory-transform-uppercase\t41707269636f54\n",
            "id:trim\tfactory-transform-trim\t2020506561722020\n",
            "id:hex\tfactory-transform-hexEncode\t50656172\n",
            "id:length\tfactory-transform-length\t50656172\n",
        )),
        concat!(
            "id:lower\t61707269636f74\n",
            "id:upper\t41505249434f54\n",
            "id:trim\t50656172\n",
            "id:hex\t3530363536313732\n",
            "id:length\t34\n",
        )
    );
}

#[test]
fn factory_prefix_matching_and_generic_identity_are_not_registry_lookup() {
    assert_eq!(
        replay(concat!(
            "factory-transform-lowercasePear\t50654172\n",
            "factory-transform-trimLeftPear\t2020506561722020\n",
            "factory-transform-none\t50654172\n",
            "factory-transform-LOWERCASE\t50654172\n",
            "factory-transform-pear\t50654172\n",
            "factory-transform-\t50654172\n",
            "factory-transform-lowercase\t\n",
        )),
        concat!(
            "70656172\n",
            "506561722020\n",
            "50654172\n",
            "50654172\n",
            "50654172\n",
            "50654172\n",
            "\n",
        )
    );
}

#[test]
fn factory_transport_errors_are_explicit_and_component_route_is_unchanged() {
    assert_eq!(
        replay(concat!(
            "factory-transform-lowercase\t0\n",
            "factory-transform-lowercase\tzz\n",
            "factory-transform-lowercase\n",
            "factory-transform-lowercase\t50656172\t70656172\n",
            "transform-lowercase\t41707269636f54\n",
            "transform-pear\t50656172\n",
        )),
        concat!(
            "invalid_hex_length\n",
            "invalid_hex\n",
            "adapter_field_count\n",
            "not_supported_operator\n",
            "61707269636f74\n",
            "unsupported_transformation\n",
        )
    );
}

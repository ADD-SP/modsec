use modsec::Engine;

#[test]
fn session_and_user_identity_labels_are_accepted() {
    for variable in ["SESSIONID", "USERID"] {
        let rules =
            format!("SecRuleEngine On\nSecRule {variable} \".*\" \"id:981001,phase:1,pass\"\n");
        Engine
            .load(&rules)
            .unwrap_or_else(|error| panic!("{variable} should load: {error}"));
    }
}

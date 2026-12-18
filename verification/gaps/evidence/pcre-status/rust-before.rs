use modsec::Engine;
fn main() {
    for name in ["MSC_PCRE_ERROR", "MSC_PCRE_LIMITS_EXCEEDED"] {
        let source = format!("SecRuleEngine On\nSecRule {name} \"@streq 0\" \"id:74001,phase:1,pass,nolog\"\n");
        match Engine.load(&source) {
            Ok(_) => println!("{name}: accepted"),
            Err(error) => println!("{name}: rejected: {error}"),
        }
    }
}

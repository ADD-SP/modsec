use modsec::{Engine, operators::IpMatch};
fn main() {
    for text in include_str!("cases.txt").lines() {
        let rule = format!(
            "SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Label \"@ipMatch {text}\" \"id:854411,phase:1,pass,log,msg:'prefix'\"\n"
        );
        let (_, initialized) = IpMatch::initialize_component(text);
        println!(
            "{text}\tcomponent={}\tpublic={}",
            u8::from(initialized.is_ok()),
            u8::from(Engine.load(&rule).is_ok())
        );
    }
}

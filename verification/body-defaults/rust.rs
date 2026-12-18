use modsec::{Engine, Header, Request};

fn main() {
    for mode in ["On", "DetectionOnly", "Off"] {
        for action in ["", "Reject", "ProcessPartial"] {
            for no_files in [false, true] {
                let directive = if action.is_empty() {
                    String::new()
                } else {
                    format!("SecRequestBodyLimitAction {action}\n")
                };
                let (total, files) = if no_files { (64, 4) } else { (4, 64) };
                let rules = Engine.load(&format!(
                    "SecRuleEngine {mode}\nSecRequestBodyAccess On\nSecRequestBodyLimit {total}\nSecRequestBodyNoFilesLimit {files}\n{directive}SecAction \"id:281502,phase:2,pass,log,msg:'body phase'\"\n"
                )).unwrap();
                let headers = [Header {
                    name: b"Content-Type",
                    value: b"application/x-www-form-urlencoded",
                }];
                let mut tx = rules.transaction(
                    Request::new("POST")
                        .with_headers(&headers)
                        .with_request_body(b"a=pear"),
                );
                let phase1 = tx.process_request_headers();
                let phase2 = tx.process_request_body();
                println!(
                    "mode={mode} action={action:?} no_files={no_files} phase1={phase1:?} phase2={phase2:?} decision={:?} messages={}",
                    tx.request_body_decision(),
                    tx.messages().len()
                );
            }
        }
    }
}

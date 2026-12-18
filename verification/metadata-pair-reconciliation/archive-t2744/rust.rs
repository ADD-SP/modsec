use modsec::{Engine,Request};
fn main(){for (name,rule) in [
("quoted_forward","accuracy:'7',maturity:'8'"),("quoted_reverse","maturity:'8',accuracy:'7'"),
("bare_repeat_acc","accuracy:1,accuracy:2,maturity:3"),("bare_repeat_mat","maturity:8,accuracy:7,maturity:9"),
("mixed_reject","accuracy:7,maturity:'8'"),("mixed_opposite","accuracy:'7',maturity:8")]{
 for directive in ["SecRule","SecAction"] { let id=if directive=="SecAction" {912301}else{912302};
 let source=if directive=="SecAction"{format!("SecRuleEngine On\nSecAction \"id:{id},phase:1,pass,log,msg:'synthetic',{rule}\"\n")}else{format!("SecRuleEngine On\nSecRule REQUEST_URI \"@contains /\" \"id:{id},phase:1,pass,log,msg:'synthetic',{rule}\"\n")};
 print!("case={name}_{directive} "); match Engine.load(&source){Err(e)=>println!("load=reject error={e}"),Ok(rules)=>{println!("load=accept");let mut tx=rules.transaction(Request::with_uri(b"GET",b"/x")); match tx.process_request_headers(){Err(e)=>println!("headers=error {e}"),Ok(o)=>println!("headers={o:?} messages={:?}",tx.messages().iter().map(|m|(&m.rule_id,&m.message,&m.accuracy,&m.maturity,&m.severity,&m.logdata)).collect::<Vec<_>>())}}}
 }
}}

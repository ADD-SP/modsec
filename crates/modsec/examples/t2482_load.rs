use modsec::Engine;
use std::error::Error;
fn main() {
    for directive in ["SecAction", "SecRule REQUEST_METHOD \"@streq GET\""] {
        for actions in [
            "id:pear,phase:1,pass,log,msg:'fruit'",
            "id:71001,phase:,pass,log,msg:'fruit'",
            "id:71001,phase:1,pass,log,msg:'fruit'",
            "id:pear,phase:1,pass,log,msg:",
            "id:71001,status:,phase:1,pass,log",
            "id:71001,phase:1,pass,log,msg:",
            "id:pear,phase:,pass,log",
        ] {
            let input = format!("{directive} \"{actions}\"\n");
            println!("INPUT {input}");
            match Engine.load_with_source(&input, "fruit-label") {
                Ok(_) => println!("ACCEPT"),
                Err(error) => {
                    println!("TYPED {error:?}\nDISPLAY {error}");
                    if let Some(cause) = error.source() {
                        println!("CAUSE {cause:?} / {cause}");
                        if let Some(inner) = cause.source() {
                            println!("INNER {inner:?} / {inner}");
                        }
                    }
                }
            }
        }
    }
}

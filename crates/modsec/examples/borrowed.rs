//! Borrow request bytes for a transaction and move it to a scoped worker.

use std::thread;

use modsec::{
    Engine,
    compile::ir::Phase,
    input::{RequestInput, TransactionInput},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::compile_source(
        1,
        b"SecRule REQUEST_METHOD \"@streq POST\" \"id:1,phase:1,deny,status:403\"\n",
    )?;
    let method = b"POST";
    let uri = b"/private";
    let body = b"payload";
    let input = TransactionInput {
        request: RequestInput::borrowed(method, uri, body),
        ..Default::default()
    };

    thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut transaction = engine.transaction(&input);
                transaction.process_phase(Phase::RequestHeaders)?;
                assert_eq!(
                    transaction.intervention(),
                    Some(&modsec::runtime::Intervention::Deny(None))
                );
                Ok::<_, modsec::error::EngineError>(())
            })
            .join()
            .expect("worker did not panic")?;
        Ok::<_, modsec::error::EngineError>(())
    })?;
    Ok(())
}

//! Decode the official regression JSON without modifying or copying its fixture.
//! This first-stage driver emits the typed JSON event stream for replay tooling.
use json_event_parser::{JsonEvent, SliceJsonParser};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    for path in args.by_ref() {
        let bytes = fs::read(&path)?;
        let events = SliceJsonParser::new(&bytes).collect::<Result<Vec<_>, _>>()?;
        let mut cases = 0usize;
        let mut in_case = false;
        for event in &events {
            match event {
                JsonEvent::StartObject if !in_case => {
                    cases += 1;
                    in_case = true;
                }
                JsonEvent::EndObject if in_case => in_case = false,
                _ => {}
            }
        }
        println!(
            "fixture={path} bytes={} json_events={} cases={cases}",
            bytes.len(),
            events.len()
        );
        for event in events {
            println!("{event:?}");
        }
    }
    Ok(())
}

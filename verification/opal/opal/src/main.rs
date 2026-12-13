use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// A line-oriented persistent adapter process. One process is reused for all cases.
struct Worker {
    child: Child,
    input: io::BufWriter<ChildStdin>,
    output: io::BufReader<ChildStdout>,
    name: String,
}

impl Worker {
    fn start(exe: &str) -> Result<Self, String> {
        let mut child = Command::new(exe)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("cannot start {exe}: {e}"))?;
        let input = child.stdin.take().ok_or("missing child stdin")?;
        let output = child.stdout.take().ok_or("missing child stdout")?;
        Ok(Self {
            child,
            input: io::BufWriter::new(input),
            output: io::BufReader::new(output),
            name: exe.into(),
        })
    }

    fn request(&mut self, input: &Value) -> Result<Value, String> {
        serde_json::to_writer(&mut self.input, input).map_err(|e| e.to_string())?;
        self.input
            .write_all(b"\n")
            .and_then(|_| self.input.flush())
            .map_err(|e| format!("{} stdin: {e}", self.name))?;
        let mut line = String::new();
        let n = self
            .output
            .read_line(&mut line)
            .map_err(|e| format!("{} stdout: {e}", self.name))?;
        if n == 0 {
            return Err(format!(
                "{} exited before replying (status {:?})",
                self.name,
                self.child.try_wait().ok().flatten()
            ));
        }
        serde_json::from_str(&line).map_err(|e| format!("{} returned invalid JSON: {e}", self.name))
    }
}

fn normalize(v: &Value) -> Value {
    // Preserve every observation; timestamps/IDs are deliberately not erased without a declared mapping.
    v.clone()
}

fn process(line: &str, actual: &mut Worker, reference: &mut Worker) -> Value {
    let parsed: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return json!({"status":"invalid_input","error":e.to_string()}),
    };
    if parsed.get("v") != Some(&json!(1))
        || !parsed
            .get("rules")
            .is_some_and(|x| x.is_string() || x.is_array())
        || !parsed.get("transactions").is_some_and(Value::is_array)
    {
        return json!({"id":parsed.get("id"),"status":"unsupported","error":"requires v1, byte-encoded rules, and transaction array"});
    }
    let (a, r) = match (actual.request(&parsed), reference.request(&parsed)) {
        (Ok(a), Ok(r)) => (a, r),
        (a, r) => {
            return json!({"id":parsed.get("id"),"status":"execution_error","actual":a.err(),"reference":r.err(),"input":parsed});
        }
    };
    let na = normalize(&a);
    let nr = normalize(&r);
    json!({"id":parsed.get("id"),"status":if na==nr {"equal"} else {"different"},"actual_raw":a,"reference_raw":r,"actual_normalized":na,"reference_normalized":nr,"input":parsed})
}

fn main() {
    let mut args = std::env::args().skip(1);
    let actual = args.next().unwrap_or_else(|| "opal-candidate".into());
    let reference = args.next().unwrap_or_else(|| "opal-reference".into());
    let (mut actual, mut reference) = match (Worker::start(&actual), Worker::start(&reference)) {
        (Ok(a), Ok(r)) => (a, r),
        (a, r) => {
            eprintln!(
                "adapter startup failed: actual={:?}; reference={:?}",
                a.err(),
                r.err()
            );
            std::process::exit(2);
        }
    };
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let result = match line {
            Ok(s) => process(&s, &mut actual, &mut reference),
            Err(e) => json!({"status":"input_error","error":e.to_string()}),
        };
        if serde_json::to_writer(&mut stdout, &result).is_err() || writeln!(stdout).is_err() {
            break;
        }
        let _ = stdout.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adapters_are_reused_as_line_oriented_workers() {
        let out = process(
            r#"{"v":1,"id":"x","rules":"","transactions":[]}"#,
            &mut Worker::start("/bin/cat").unwrap(),
            &mut Worker::start("/bin/cat").unwrap(),
        );
        assert_eq!(out["status"], "equal");
        assert_eq!(out["actual_raw"]["transactions"], json!([]));
    }
    #[test]
    fn rejects_unsupported_version() {
        let out = process(
            r#"{"v":2,"rules":"","transactions":[]}"#,
            &mut Worker::start("/bin/cat").unwrap(),
            &mut Worker::start("/bin/cat").unwrap(),
        );
        assert_eq!(out["status"], "unsupported");
    }
}

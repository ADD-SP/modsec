# T-1369 native variable measurement (participating designer, not independent review)

## Scope and identity
Unchanged installed public ModSecurity v3.0.17 API in disposable scratch; no repository edits, instrumentation, network interactions, response phases or connection setup. Synthetic offline POST /fruit HTTP/1.1 only, Content-Type: application/json followed by Content-Length. Explicit JSON selector is the sole difference between selected.conf and unselected.conf. Only phases 1, 2, 5. No implementation or Rust verification performed here; author owns that work.

Original checked-in verification/gaps/t1318/common.conf was copied unchanged: 5779 bytes, SHA256 a7ef0533a39258a72c336882688039e1b2619bb24d1e52f8ed586dc732621bc7. Its only invocation is load-only: native LOAD 36 (accepted), no transaction. Original source checkout 392ac85b67cf6a7c796728b0ee175a549020d0f5. Minimal interpolation-only plain file minimal-load.conf also accepted (LOAD 1).

## Observations
PMSG=REQBODY_PROCESSOR_ERROR_MSG; BMSG=REQBODY_ERROR_MSG; PE=REQBODY_PROCESSOR_ERROR; BE=REQBODY_ERROR.

All eight transactions begin fresh and phase1 with PMSG="", BMSG="", PE="", BE="". Both message variables evaluate as one empty scalar, NOT absent: public AnchoredVariable.evaluate count=1; rule &REQBODY_PROCESSOR_ERROR_MSG yields 1 at each observed phase.

At phase2, retained through phase5:
* Selected valid {"fruit":"pear"} (16 bytes, cap 16): PMSG="", BMSG="", PE="0", BE="0".
* Selected empty: same.
* Selected benign incomplete {"fruit": : both messages equal "JSON parsing error: parse error: premature EOF\n" (final byte actual LF), PE="1", BE="1".
* Selected valid {"fruit":"banana"} above 16-byte no-files cap: PMSG="", BMSG="Request body excluding files is bigger than the maximum expected.", PE="", BE="1". No JSON parser error was published.
* Unselected controls (all four bodies): PMSG="", BMSG="", PE="0", BE="0".

The client dumps tx.m_rulesMessages after processLogging, retaining m_rule.m_ruleId, m_message and m_data. The benign syntax-error case has nonempty interpolated PMSG/BMSG and direct REQBODY_PROCESSOR_ERROR_MSG @rx . matches at phases2/5. This is real public retained logdata, not inference from status or a formatted callback. Native stderr fallback logs are also retained unchanged. Raw m_data contains a real newline; std::quoted does not escape LF. No normalization was applied.

## Source consistency
src/transaction.cc:694-766 sets only body error/message and inbound error on no-files policy, skips JSON processing then; ordinary JSON parser errors set both messages/statuses, successful/empty JSON sets statuses zero without assigning messages. src/anchored_variable.cc:30-80 constructs empty scalar and evaluate(vector) always publishes one value for a named variable; resolveFirst returns null for empty, a separate API. The variable wrapper's internal label PROCESSOR_ERROR_MSG does not prevent full REQBODY_PROCESSOR_ERROR_MSG rule loading or interpolation. Installed headers match source headers for transaction and anchored variable.

## Reproduction and files
Artifact is a plain UTF-8 JSON mapping of relative filename to exact text, no binaries/archives. Restore files in a fresh scratch directory using Python json.load and Path.write_text, then sh reproduce.sh. This rebuilds the complete C++ source client.cpp, loads original-common.conf once, loads minimal-load.conf, runs selected.conf/unselected.conf with valid.json/incomplete.json/above-cap.json/empty.json, and checks retained observations via assertions.py.
The actual work directory was /tmp/t1369-evidence; all inputs are provided. Compile: g++ -std=c++17 client.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t1369-native-client. Single-case example: /tmp/t1369-native-client selected.conf incomplete.json. No response or connection API calls.

Build, native execution and assertion checks passed separately. No Rust build/test/Clippy/format command was run (out of this assignment). Native source excerpts, environment/library hash/version/link dependencies, exact client/config/inputs, commands and complete raw outcomes are included. Original file was not re-invoked for the final client vector-cleanup-only edit; other eight cases were rerun with final client. Initial missing root config.h probe was corrected to src/config.h; feature flags retained.

Source provenance uses the prescribed tarball hash and installed runtime identity. Local LICENSE is Apache-2.0; identifiers of published fixed advisories were inspected from supplied release CHANGES, without reproducing them. This is not a current exhaustive advisory audit. No dependency additions, production native linkage, Rust release changes or unsafe production changes.

## Action and limits
Do not restore unconditional empty behavior. Implement a distinct state-backed message with actual publication on supported processor errors; do not silently alias the general body error message because no-files policy proves they differ. Separate status/argument changes remain out of scope. If current Rust has no supported parser capable of this error state, document that limitation explicitly rather than implying equivalence from the empty controls. Author must preserve this native evidence, original load comparison, genuine next blocker, permanent regressions and EN/ZH documentation. These are participating-design measurements, not independent acceptance evidence. JSON only measured; XML/multipart/other configurations are not tested.

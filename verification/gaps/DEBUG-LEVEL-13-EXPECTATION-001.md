# DEBUG-LEVEL-13-EXPECTATION-001

- **Category / status:** verification expectation mismatch; resolved in this PR (the implementation behavior is compatible for the observed values).
- **Scope:** ordinary loading of `SecDebugLogLevel` numeric and malformed values; no transaction or debug-log event compatibility claim.
- **Discovery SHA:** `816ea32b36d74299458a2fdfc384f1e7be23be7c`.
- **Trigger and evidence:** `cargo test -p modsec --test message_logging debug_log_level::invalid_or_out_of_scope_debug_levels_are_rejected --locked -- --exact` failed because the test rejected `13`. Native comparison used the unmodified installed ModSecurity 3.0.17 public C++ `RulesSet::load` API and ordinary in-memory config strings. Exact probe source and commands:

  ```sh
  cat >/tmp/secdebug.cc <<'EOF'
  #include <modsecurity/rules_set.h>
  #include <iostream>
  int main() {
      for (auto value : {"0", "1", "9", "10", "13", "-1", "apple"}) {
          modsecurity::RulesSet rules;
          std::string config = "SecDebugLogLevel " + std::string(value) + "\n";
          int result = rules.load(config.c_str());
          std::cout << value << " " << (result == 0 ? "accepted" : "rejected") << "\n";
      }
  }
  EOF
  pkg-config --modversion modsecurity
  g++ /tmp/secdebug.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/secdebug
  /tmp/secdebug
  ```

  Output: `3.0.17`, then `0 accepted`, `1 accepted`, `9 accepted`, `10 accepted`, `13 accepted`, `-1 rejected`, `apple rejected`. The fixture passed to load was `SecDebugLogLevel VALUE\n`; no modified upstream source or external traffic was used.
- **Rust observation:** the required focused command failed at `crates/modsec/tests/phase_diagnostics/debug_log_level.rs:96` with `accepted "13"`. Existing ordinary-level tests already load decimal values above 9. Production parsing accepts digit-only values in the representable nonnegative `i32` range and rejects malformed forms.
- **Root cause:** a stale test assertion treated `13` as invalid despite native v3.0.17 accepting it and the current ordinary-level grammar accepting decimal levels without a single-digit cap. This is a test expectation defect, not an engine behavior gap.
- **Fix / regression:** remove `13` from malformed controls and assert its retained effective value as a valid ordinary setting; retain empty, negative, and nonnumeric rejection controls.
- **§6.4 scope:** test-only change and Markdown evidence; no unsafe function, unsafe block, unsafe impl, FFI wrapper, contract, or dependency changed. No unsafe-specific review target introduced.
- **Verification:** pending PR checks. Independent native probe command/output as above.

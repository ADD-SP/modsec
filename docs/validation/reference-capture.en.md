# ModSecurity reference batch capture

`tools/reference-capture` is a local-only batch observation tool for the
preinstalled, unmodified ModSecurity 3.0.17 library. It uses only the public
C++ API and is not linked into the production Rust crate. Build and run from
the repository root:

```sh
tools/reference-capture/build.sh
tools/reference-capture/reference-capture tools/reference-capture/fixtures/batch.tsv
```

The TSV manifest has one `case_id<TAB>rules_path` row per case. Paths are
relative to the current working directory. Each case loads one rules file,
preserves the raw parser diagnostic and load return value, and, only after a
successful load, runs a fixed benign synthetic localhost transaction. One JSON
object per line records case identity, rules path, load result/diagnostic, and
the integer returns from connection, URI, request/response, and logging API
calls. A failed load is a reference observation, not a tool failure. Malformed
manifest rows, unreadable manifests, and a non-3.0.17 runtime are tool errors.

Fixtures intentionally exercise one benign accepted rule and one invalid rule.
They make no network requests and send no external traffic. Do not put secrets,
real user data, or externally sourced traffic in fixtures.

## Observation limits

This first capture stage does not judge compatibility or compare against the
Rust engine. API return values alone do not describe matched rules, captures,
variable/collection state, actions, interventions, audit/error logs, or
cross-transaction state. Those observations are not captured here. Request and
response bodies are empty; the fixture cannot establish body-processing
behavior. The tool does not instrument or modify ModSecurity. Returned phase
integers are recorded verbatim and are not interpreted as a compatibility
verdict.

# Multipart filename charset case 1 exclusion evidence

Status: excluded as an unconfirmed engine gap; the reported Rust load rejection
is not reproducible through the public API with the fixture's exact rules.

## Fixture and retained reference observation

The source is the unmodified
`/opt/modsecurity-3.0.17/test/test-cases/regression/variable-MULTIPART_FILENAME_CHARSET.json#1`
in the v3.0.17 source tree. The exact rules are:

```apache
SecRuleEngine On
SecRule &MULTIPART_FILENAME_CHARSET "@gt 0""id:1,phase:2,deny,t:none,chain"
SecRule MULTIPART_FILENAME_CHARSET "!@within utf-8,iso-8859-1,us-ascii" "t:lowercase"
```

The exact request body is 329 ASCII bytes, SHA-256
`f4a7eff0b0e81822b0553350e6e6ee47fc72d32a12aed5c1587dbb0f9a6ce73c`, equal
to the fixture's Content-Length. T-3343's retained record reports unmodified
native v3.0.17 load return 1, all seven stage calls returning 1, and HTTP 200.
It reports a Rust load rejection but retains no typed error. This native result
is inherited evidence and was not rerun in this task.

## Public API replay and adapter boundary

An exact-rule public `Engine.load` replay returned `Ok(RuleSet)`. Its parsed
rule is a two-member chain, with `MULTIPART_FILENAME_CHARSET > 0` as the first
condition and negated `@within` as the second. The permanent regression at
`crates/modsec/tests/request_body_contracts/multipart_filenames.rs`,
`official_charset_case_one_accepts_plain_filename_without_charset`, exercises
those unchanged rules, the exact request bytes and the request header/body
phases; it passes with `Outcome::Continue`, consistent with HTTP 200.

The staged regression adapter was also invoked on the original case ID, using
`verification/modsecurity-regression/execute.py` and its Rust public bridge.
It records the case as held with `rule_outside_inert_subset`; that path does not
call `Engine.load`. Thus the staged adapter cannot reproduce the reported
rejection and is not evidence for or against the engine. The original body is
ASCII and its byte count equals Content-Length, so no chunk C-string truncation
or text decoding difference was identified.

## Conclusion and limits

The original reported rejection is excluded as a confirmed engine gap because
an exact direct public API load and runtime replay pass. No production change
was needed. We cannot identify why the prior inventory record labeled Rust
load rejection: it has no retained error, and the staged adapter explicitly
holds the rule syntax. The official native output is inherited, not a fresh
paired run. This exclusion applies only to this one fixture; all other
multipart parser and variable fixture rows remain outside this evidence.

Reproduction:

```sh
cargo test -p modsec --test request_body_contracts official_charset_case_one --locked
cargo test -p modsec --test request_body_contracts --locked
```

The test was added on base `332a70c915bfa94b90d084a9c35102a88824055b` and
verified at checkpoint `3b23877c10e2984e6042cd81f2686a02c2d164d8`.

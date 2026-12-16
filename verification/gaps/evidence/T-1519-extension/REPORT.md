# T1519 bounded native label extension (2026-12-16)

Participating design evidence requested by Driver for #800 finding 6364287873; not independent verification or a Rust result. Extends prior native archive 384a7de5-5653-4ef5-a537-e82d3b4e0440 based on #783 public 7756857000. No repository edits, traffic, instrumentation or security testing.

## Exact scope and measured results

12 labels, two per class: ASCII mixed alphanumerics AbC7/Z9x2; digits 17/204; CJK fruit 梨/桃; Cyrillic fruit манго/банан; fruit symbols 🍐/🍒; letter+fruit symbols A🍐/桃🍒. These are selected exemplars, not enumeration. labels.json and generate.py preserve exact UTF-8. Each input is:

    SecRuleEngine On<NL>SecRule REQUEST_METHOD "@streq GET" "id:98641,phase:1,pass,log,msg:'<LABEL>"

NL is LF or CRLF between statements. eof ends immediately after final double quote. newline appends corresponding ordinary NL. valid adds single quote before final double quote, no final NL. There are no added declarations. All 72 exact fixtures and hashes retained; stdout contains original config_hex.

144 actual fresh processes =72 inputs x memory/file. Each fresh ruleset creates GET, POST, GET independent transactions, URI /fruit, HTTP version 1.1. Public retained tx.m_rulesMessages exposes ordered rule ID, phase, m_message and m_data; no inference from warning text. Both modes consume the identical binary input file, memory without normalization.

All 144 load=1, empty parser error. All matching GETs produce exactly one message: id98641 phase1, empty data. All POSTs produce zero; fresh GET repeats first GET bytes/order. Both stage methods return1; intervention=false, disruptive=0,status200. No message normalization.

| Input | Exact effective msg |
|---|---|
| eof | label UTF-8 bytes followed by literal double quote 22 |
| newline LF | label +220a |
| newline CRLF | label +220d0a |
| valid complete quoted msg | label alone |

Every label follows this pattern, in both modes and both interior NL styles. summary.tsv records every message hex; raw/ preserves stdout/stderr for every process. Analysis passed 144 processes/432 transactions. No Rust paired result or regression execution claimed. Author must add Rust observations and permanent tests; semantic gap remains OPEN until independently confirmed.

## Original source basis, not a universal acceptance claim

Copies in source/ byte-match required upstream tar archive:
- scanner.ll:115 ACTION_MSG case-insensitive token; :579 enters EXPECTING_ACTION_PREDICATE.
- :680-684 single quote enters ACTION_PREDICATE_ENDS_WITH_QUOTE.
- :446 FREE_TEXT_QUOTE_MACRO_EXPANSION includes broad [^%'] alternative, not ASCII-only or fruit-name recognition. Ordinary letters, digits, UTF-8 bytes, final double quote and NL can fall in that text class. This explains why alphabet restrictions are not inherent to this path.
- :695-699 returns FREE_TEXT_QUOTE_MACRO_EXPANSION; a single quote transitions out. Global EOF :1269ff returns END when current buffer ends.
- parser.yy:2873-2875 constructs Msg from run_time_string; :3154-3170 appends text without adding or stripping the final double quote.
- msg.cc:51-62 evaluates text and directly assigns ruleMessage.m_message.

This source reading supports byte-class behavior for measured ordinary labels. It is NOT a proof for all Unicode, punctuation, whitespace, quotes, escapes, macros, NUL, continuation, Includes, unfinished sources followed by declarations, or malformed-action syntax. None was explored. Scope decisions remain author's responsibility; preserve existing errors/regressions. Following-label order was already measured with a VALID separate rule in prior archive, not rerun/expanded here.

## Reproduction and provenance

In assigned reference image extract archive and enter T1519-extension:

    bash commands.sh
    python3 analyze.py
    bash env.sh
    sha256sum -c fixture-hashes.txt

Example isolated invocation, after compilation:

    ./native memory "$PWD/fixtures/cjk1-lf-eof.conf"
    ./native file "$PWD/fixtures/cjk1-lf-eof.conf"

commands.sh regenerates exact fixtures, compiles public client (g++ -std=c++17 -O2 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity)), invokes each file/mode in separate process. Executable retained. Source is unchanged from prior evidence. No custom policy.

environment.txt captures Debian13 x86_64, g++14.2, pkg-config3.0.17, runtime ModSecurity v3.0.17, ldd, original reference build options, library/archive hashes, locale/loader settings. Existing reference build reused, not rebuilt. Required archive sha256 f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50 verified. All 494 shipped src/headers files byte-match archive; seven installed client headers match; installed library equals build-tree library (e3b2709cc33c83832278f57f4008a6ecf21ae22975c4910760a8ba76bec593d0).

Upstream Apache-2.0 LICENSE, SECURITY.md and published release notes retained/read-only. Local published advisory references retained in published-advisory-references.txt; no online freshness/clean-security assertion or reproduction. No production dependency changes; cargo audit/deny optional, not run.

Checks separate: native compilation exit0; execution exit0; analysis exit0; final environment/integrity capture exit0. Initial environment attempt before binary/fixtures existed failed (ldd/no fixtures); resolved by compiling/generating inputs, final command succeeded. No Rust build/test/Clippy/fmt/coverage performed; no product commit/head acceptance claimed. Scratch only.

## Limits / §5.5 handoff

Native observations only; FINAL-ACTION-DELIMITER-001 remains OPEN. No product changes or Rust acceptance claim. Author owns paired Rust evidence, regression and EN/ZH gap updates. Prior four exact public inputs and valid following-label evidence remain in prior archive. This extension does not retract or replace them. No independent review or merge decision.

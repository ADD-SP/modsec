## Independent actual-integrated-main comparison (T-2252)

**Ordered ordinary TX-effect repair confirmed in the tested cases; a remaining ordinary retained-message MATCHED_VAR discrepancy is reproduced. Not acceptance.**

Actual primary, executing scratch and fresh reproduction-clone `git rev-parse HEAD` all returned **8d0e9271e374a8bc76c38674e67a10915ab44c7e**. Verified merged PR head **e34caf1029c6024bc89a5ecc77c156547c064562**. Newly compiled BEFORE consumer used actual pre-merge main **ace024c44c4455d43766dee059732a1c0eed8b9b**, the first parent of merge9780d15—not moving PR base/task fork. This report measures integrated main, not native execution at the PR branch head.

Read public #1059 comment7799402950 and #1042 comment7794921185 in full, verified T-2165/T-2128 mounted endpoints, located the new shared `multi_match.rs` regressions and native source examples, then independently wrote and built working Rust/C++ clients. No author binary/script/results were executed or counted.

### Actual paired results

Both consumers read **one shared physical file per configuration and the same ordered input TSV**. Same method/URI, HTTP/1.1, loopback endpoints/ports, no headers/body appends, response200, connection→request headers/body→response headers/body→logging. Native `processURI(uri,method,"1.1")` is checked by method/URI/status known-answer rules. Observations are actual ordered public native `m_rulesMessages` (`rule_message.h`) and Rust `messages()`, with expanded TX/capture witnesses through phases1–5. Raw native phase returns1 and Rust Continue remain separately preserved, not treated as equivalent numeric outcomes.

Final13 configurations×19 transactions, plus two minimized configurations×3 transactions: **253 transaction pairs /1265 cumulative snapshots;832 equal BEFORE→1150 AFTER; zero previously equal snapshots regressed.** Repeats/snapshots are not unique random-case counts.

Six fresh ordinary configurations—both selector orders, capture/no-capture, sequential intervening assignments, primary rule in phase2/phase3—agree **570/570 snapshots**. Method Medlar, URI `/orchard?basket=Salak&basket=Medlar`:
- Query→method, BOTH: n3; path **seed/Medlar/Salak/Medlar**; pairs **start[1:Medlar][2:Salak][3:Medlar]**; capture Medlar; exactly one fruit225210 message.
- Method→query, BOTH: path **seed/Medlar/Medlar/Salak**; final capture Salak; one fruit message.
- GET `/orchard?basket=Kiwi`: no225210, n0/path seed/pairs start/empty capture, on both.
- Distinct reversed values, three hits/interleaved miss, tied repeats, empty between hits, method-only, query-only, absent/empty/miss and fresh-after-positive also executed.

Public mixed Mulberry/Persimmon scenario reconstructed under our shared witnesses now gives BOTH n3/path seed/Persimmon/Persimmon/Mulberry/capture Mulberry; parent gives n1. Guava→guava multiMatch and scalar quince→QUINCE→quince controls agree on both current and parent; the latter agreement is not attributed to #1081. Historical scenarios are reconstructed, not claimed to recover exact old fixture bytes.

### Actionable remaining ordinary message discrepancy

Shared minimized rules:
```apache
SecRuleEngine On
SecAuditEngine Off
SecAction "id:225300,phase:1,pass,nolog,setvar:tx.n=0"
SecRule ARGS_GET:basket|REQUEST_METHOD "@rx ^(Medlar|Salak)$" "id:225301,phase:1,pass,log,t:none,setvar:tx.n=+1,msg:fruit,logdata:'n=%{tx.n};mv=%{MATCHED_VAR}'"
SecAction "id:225302,phase:2,pass,log,msg:later,logdata:'n=%{tx.n}'"
```

Fresh **Salak /fruit?basket=Medlar**:
- Native single225301 actually logs **n=2;mv=Salak**.
- Rust single225301 actually logs **n=2;mv=Medlar**.
- Parent Rust logs n=1;mv=Medlar: this is residual underrepair, **not a newly introduced regression**.
- Add `capture` and `;cap=%{tx.1}`: native **n=2;mv=Salak;cap=Salak**, Rust **n=2;mv=Medlar;cap=Salak**.
- Later phase2 n2 agrees; GET `/fruit?basket=Kiwi` has no225301/later n0 on both. Repeating the positive after this negative reproduces.
- Retained disagreement persists through phase5 (10/15 snapshots unequal in each minimized configuration).

The broader MATCHED_VAR-based path variant agrees on replayed n/path/pairs, but its direct retained fruit-log MATCHED_VAR differs20/95 snapshots. This is observable logdata, not an internal-order requirement. Please preserve corrected per-candidate TX effects/final capture/single-message multiplicity when addressing retained-message expansion context.

### Separate controls, not conflated

- multiMatch mixed control:60/95 agree both before/after;35 ordered-path/capture snapshots still differ.
- Original named basket selector plus target-added **second named key**:55/95 agree both;40 differ. Example two distinct basket hits: native path seed/Medlar/Salak, Rust seed/Salak/Salak.
- A different target-update control—original REQUEST_METHOD plus added named basket—agrees95/95 after. This does not clear the preceding target-added residual.

### Durable evidence / checks / limits

Source-only bundle **80aae388-48b1-44c7-948d-9acb361df511**, SHA256 **128e5b9e8ab7ac40d96bb32cf3faba90b11443a3b783a10bde7ef8ed22facff9**, local `/tmp/T2252-final-source-evidence.tgz`: BOTH final programs, all shared configs/TSVs, minimized positive/negative, initial exploration, all native/current/parent raw messages and returns, decoded mismatches, versions/origins, build/test logs, reproduction commands and full REPORT.md. Individual Rust/C++ source artifacts: **85053ee8-5bd2-433e-b1d6-f1dde85c2eb3**, **7d6c4195-e2aa-4b68-9ce1-2f4095bdcf6a**.

Run extracted `bash reproduce.sh /path/to/git-checkout /tmp/new-output`. I actually ran this source-only rebuild in a fresh isolated clone: all30 native/main stdout files reproduced byte-for-byte; parent15 files separately matched. Fixture hashes unchanged. No archived executable needed/included.

Separate checks at exact integrated main: locked Rust consumer build PASS; C++17/pkg-config source build PASS; `cargo test --locked -p modsec --test multi_match` **18 passed**; `cargo test --locked -p modsec --lib` **282 passed**. Normal locked Cargo resolution, not offline. Clippy, formatting, workspace/official suites and random acceptance volume NOT RUN.

rustc/cargo1.100.1, g++14.2.0, installed unmodified ModSecurity3.0.17 under /usr/local; AppendixA reference archive SHA256 verified. Installed native library reused, not independently rebuilt; optional-feature inventory incomplete. No production edits/native linkage, instrumentation, intervention calls, traffic, adversarial inputs, policies/corpora or credentials. Audit/error sinks, arbitrary selectors/transforms, chains, persistence/concurrency and phase reentry omitted. Native TX is witnessed through public expanded messages; not all captures/host outcomes are observed. Finite §5.1 evidence only; remaining ordinary message discrepancy and distinct controls stay open.


<!-- kon-swarm:a86ca869d25c8697da4563b69b194afcd9005c20ec12149267d0889afbe88a3f -->

# UNIT-TRANSFORM-001: transformation fixture output observations differ

- Historical count invalidation: the earlier 31-difference tally from replaying fixture escape spellings as literal UTF-8 is invalid and superseded. Do not cite it as fixture discrepancies. This entry tracks only the historical 18 per-case observations from corrected replay commit `d76b5458ec64675daf0d88ed6965d9b98b04acea`; they are superseded as a current index by the 20 rows below.

- Category/status: verification discrepancy; uninvestigated.
- Scope: adapter observations versus expected bytes in unchanged v3.0.17 transformation unit fixtures. These are **not confirmed upstream engine incompatibilities**; independent upstream replay remains outstanding.
- Discovered at: `d76b5458ec64675daf0d88ed6965d9b98b04acea`.
- Reproducer: `python3 verification/unit-replay/replay_transformations.py`; inspect `verification/unit-replay/results/transformations.jsonl`.
- Inventory SHA-256: `595873d91d7419fa09f2ba1c8f7e5366ae0a389e1ab864d635234796319962db`.
- Results SHA-256: `47c4d9fe0cf330a15b7a3f3bb9c31f560a834a9af646e984dae0923ce12f098f`.
- Rerun totals: 381 rows partitioned into 172 matching output comparisons, 20 differing output comparisons, 188 unsupported transformation names, and 1 indeterminate upstream `json2bin` decoding row. The latter is not a pass. Fixture `ret` assertions remain separate; 189 rows have `not_asserted` (188 unsupported plus the indeterminate row).
- Root cause: not investigated; retain both expected and actual bytes in the results artifact.

| Fixture ID | Expected bytes (hex) | Adapter bytes (hex) |
|---|---|---|
| `transformations:transformations/htmlEntityDecode.json#3` | `262378673b262358673b26237867303b02673b2623613b00262361323b036126236130303b0161303b0a613b26666f6f3b` | `262378673b262358673b26237867303b26235832673b2623613b00262361323b2623336126236130303b26233161303b26233130613b26666f6f3b` |
| `transformations:transformations/htmlEntityDecode.json#4` | `2623786726235867262378673002672623610026236132036126236130300161300a6126666f6f` | `26237867262358672623786730262358326726236100262361322623336126236130302623316130262331306126666f6f` |
| `transformations:transformations/htmlEntityDecode.json#5` | `000020200020006422263c3ea0` | `262378302623583026237832302623583230262330262333320026233130302671756f7426616d70266c74266774266e627370` |
| `transformations:transformations/htmlEntityDecode.json#6` | `000020200020006422263c3ea0` | `000020200020006422263c3e266e6273703b` |
| `transformations:transformations/jsDecode.json#3` | `5c615c625c665c6e5c725c745c763f2722000a5300ff` | `5c615c625c665c6e5c725c745c765c3f27225c305c31325c31323300ff` |
| `transformations:transformations/jsDecode.json#5` | `78` | `5c78` |
| `transformations:transformations/jsDecode.json#6` | `787830` | `5c785c7830` |
| `transformations:transformations/jsDecode.json#7` | `78783000` | `5c785c783000` |
| `transformations:transformations/jsDecode.json#8` | `75` | `5c75` |
| `transformations:transformations/jsDecode.json#9` | `757530` | `5c755c7530` |
| `transformations:transformations/jsDecode.json#10` | `757530753031` | `5c755c75305c753031` |
| `transformations:transformations/jsDecode.json#11` | `75753075303175303132` | `5c755c75305c7530315c75303132` |
| `transformations:transformations/jsDecode.json#12` | `7575307530317530313200` | `5c755c75305c7530315c7530313200` |
| `transformations:transformations/urlDecode.json#3` | `20000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff` | `2b000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff` |
| `transformations:transformations/urlDecode.json#4` | `546573742043617365` | `546573742b43617365` |
| `transformations:transformations/urlDecode.json#5` | `2520` | `252b` |
| `transformations:transformations/urlDecodeUni.json#6` | `20000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff` | `20257531313030257531313031257531313032257531313033257531313034257531313035257531313036257531313037257531313038257531313039257531313061257531313062257531313063257531313064257531313065257531313066257531313130257531313131257531313132257531313133257531313134257531313135257531313136257531313137257531313138257531313139257531313161257531313162257531313163257531313164257531313165257531313166257531313230257531313231257531313232257531313233257531313234257531313235257531313236257531313237257531313238257531313239257531313261257531313262257531313263257531313264257531313265257531313266257531313330257531313331257531313332257531313333257531313334257531313335257531313336257531313337257531313338257531313339257531313361257531313362257531313363257531313364257531313365257531313366257531313430257531313431257531313432257531313433257531313434257531313435257531313436257531313437257531313438257531313439257531313461257531313462257531313463257531313464257531313465257531313466257531313530257531313531257531313532257531313533257531313534257531313535257531313536257531313537257531313538257531313539257531313561257531313562257531313563257531313564257531313565257531313566257531313630257531313631257531313632257531313633257531313634257531313635257531313636257531313637257531313638257531313639257531313661257531313662257531313663257531313664257531313665257531313666257531313730257531313731257531313732257531313733257531313734257531313735257531313736257531313737257531313738257531313739257531313761257531313762257531313763257531313764257531313765257531313766257531313830257531313831257531313832257531313833257531313834257531313835257531313836257531313837257531313838257531313839257531313861257531313862257531313863257531313864257531313865257531313866257531313930257531313931257531313932257531313933257531313934257531313935257531313936257531313937257531313938257531313939257531313961257531313962257531313963257531313964257531313965257531313966257531316130257531316131257531316132257531316133257531316134257531316135257531316136257531316137257531316138257531316139257531316161257531316162257531316163257531316164257531316165257531316166257531316230257531316231257531316232257531316233257531316234257531316235257531316236257531316237257531316238257531316239257531316261257531316262257531316263257531316264257531316265257531316266257531316330257531316331257531316332257531316333257531316334257531316335257531316336257531316337257531316338257531316339257531316361257531316362257531316363257531316364257531316365257531316366257531316430257531316431257531316432257531316433257531316434257531316435257531316436257531316437257531316438257531316439257531316461257531316462257531316463257531316464257531316465257531316466257531316530257531316531257531316532257531316533257531316534257531316535257531316536257531316537257531316538257531316539257531316561257531316562257531316563257531316564257531316565257531316566257531316630257531316631257531316632257531316633257531316634257531316635257531316636257531316637257531316638257531316639257531316661257531316662257531316663257531316664257531316665257531316666` |
| `transformations:transformations/urlDecodeUni.json#8` | `007f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff` | `257566663030257566663766257566663830257566663831257566663832257566663833257566663834257566663835257566663836257566663837257566663838257566663839257566663861257566663862257566663863257566663864257566663865257566663866257566663930257566663931257566663932257566663933257566663934257566663935257566663936257566663937257566663938257566663939257566663961257566663962257566663963257566663964257566663965257566663966257566666130257566666131257566666132257566666133257566666134257566666135257566666136257566666137257566666138257566666139257566666161257566666162257566666163257566666164257566666165257566666166257566666230257566666231257566666232257566666233257566666234257566666235257566666236257566666237257566666238257566666239257566666261257566666262257566666263257566666264257566666265257566666266257566666330257566666331257566666332257566666333257566666334257566666335257566666336257566666337257566666338257566666339257566666361257566666362257566666363257566666364257566666365257566666366257566666430257566666431257566666432257566666433257566666434257566666435257566666436257566666437257566666438257566666439257566666461257566666462257566666463257566666464257566666465257566666466257566666530257566666531257566666532257566666533257566666534257566666535257566666536257566666537257566666538257566666539257566666561257566666562257566666563257566666564257566666565257566666566257566666630257566666631257566666632257566666633257566666634257566666635257566666636257566666637257566666638257566666639257566666661257566666662257566666663257566666664257566666665257566666666` |

## Incremental bridge extension (current workspace)

The adapter now reaches 22 public enum variants through `apply_transformations`; offline replay currently yields 381 rows: 172 output matches, 20 differing byte observations, 188 unsupported transformation names, and remaining rows without output assertion / determinable observation. The detailed current row evidence is `verification/unit-replay/results/transformations.jsonl`. The table above is the historical 18-row snapshot, not a current complete discrepancy register; current entries must not be declared resolved. No independent upstream comparison has been performed.


### Current discrepancy index (replay head)

The 20 current differing byte comparisons are indexed below. For every indexed row, the exact `expected_output_hex` and `actual_output_hex`, source case fields, and independent `assertion` disposition are in the JSONL artifact; they are not inferred upstream incompatibilities. Artifact SHA-256: `47c4d9fe0cf330a15b7a3f3bb9c31f560a834a9af646e984dae0923ce12f098f`. Historical 18-row table above is a snapshot only, not the current set.

| Fixture ID |
|---|
| `transformations:transformations/base64Decode.json#5` |
| `transformations:transformations/cssDecode.json#3` |
| `transformations:transformations/htmlEntityDecode.json#3` |
| `transformations:transformations/htmlEntityDecode.json#4` |
| `transformations:transformations/htmlEntityDecode.json#5` |
| `transformations:transformations/htmlEntityDecode.json#6` |
| `transformations:transformations/jsDecode.json#3` |
| `transformations:transformations/jsDecode.json#5` |
| `transformations:transformations/jsDecode.json#6` |
| `transformations:transformations/jsDecode.json#7` |
| `transformations:transformations/jsDecode.json#8` |
| `transformations:transformations/jsDecode.json#9` |
| `transformations:transformations/jsDecode.json#10` |
| `transformations:transformations/jsDecode.json#11` |
| `transformations:transformations/jsDecode.json#12` |
| `transformations:transformations/urlDecode.json#3` |
| `transformations:transformations/urlDecode.json#4` |
| `transformations:transformations/urlDecode.json#5` |
| `transformations:transformations/urlDecodeUni.json#6` |
| `transformations:transformations/urlDecodeUni.json#8` |

## Scoped update: ordinary `t:urlDecode` plus handling (T-2448)

- Authoritative repository reference: unchanged upstream fixture cases `transformations:transformations/urlDecode.json#4` (`Test Case`) and `#5` (`%+`) expect a space in the output. Their adapter-vs-fixture observations are recorded in `verification/unit-replay/results/transformations.jsonl` at the source results SHA above. This fixture is the public gap's reference, not independent proof of runtime behavior; the paired v3.0.17 runtime report below supplies that live evidence. Neither fixture nor expectation was modified.
- Rust implementation checkpoint: `9a6a35e5dfa60a241fa9f6b8f928bd4732f34ea3`.
- Change: the shared engine transformation `Transformation::UrlDecode` now maps literal `+` to ASCII space, while retaining one-pass `%HH` decoding. `urlDecodeUni` is untouched. No transaction URI parser or form parser change is included: those input-construction paths are distinct from an explicitly requested rule transformation. This change does not claim their plus semantics are identical.
- Local synthetic observations (byte lengths): `peach+apple` (11) -> `peach apple` (11); `peach%20apple` (13) -> `peach apple` (11); `peach apple` (11) -> `peach apple` (11); `%2520` (5) -> `%20` (3), confirming single-pass decoding. These are Rust unit assertions, not upstream measurements.
- Regression command/result previously run at this checkpoint: `cargo test -p modsec --test phase1 --locked` (103 passed); the focused library unit test and nightly format check passed. The `phase1` binary is a shared grouped integration target. The existing §2.1 GET /example, POST /example, GET /example transaction regression is in that target and passed; no official upstream test suite was invoked.
- Applicability: historical fixture rows `urlDecode.json#4/#5` record expected space conversion versus literal-plus output, but fixture replay alone did not establish live v3.0.17 behavior. Participating author-side native/Rust comparison on the unmodified v3.0.17 runtime and exact Rust source checkpoint `9a6a35e5dfa60a241fa9f6b8f928bd4732f34ea3` observed direct-component and retained `MATCHED_VAR` agreement for all six benign literal cases after this change (6/6; BEFORE was 5/6). The `peach+apple` case now yields `peach apple`; `%2B` remains a literal plus in both implementations (single pass); plain space, `%20`, `%70each%20apple`, and negative `apple` controls agree. This supports the ordinary `t:urlDecode` gap's applicability; it is author-side evidence, not independent verification, and does not change fixture expectations or resolve other rows.
- Paired report artifact: `4eaf2950-2c0d-48d0-a31f-5558940496b5` (SHA-256 `33386d10c07b4f7c14502637b0c74e79ebd5b9101f55c0ad0790c400e2b500a2`). It records source/runtime identity, inputs, raw and normalized observations, commands and limits. BEFORE artifact: `3b625358-c855-4b64-a365-5da6d8411edc`.
- Limits: benign fixed fruit labels only; no service, form submission, network activity, production libmodsecurity linkage, malformed/adversarial input, or `urlDecodeUni` conclusion. This scoped fix does not resolve other rows in this discrepancy index.
### Current-head maintenance note (T-2448)

At the integrated current-main revision, detector dispatch reached by transformed candidates now lends only the input slice across the Rust/C boundary. The project C bridge owns SQLi's nine-byte fingerprint scratch, returns a scalar synchronously, and retains no Rust pointer or handle. The pinned v4.0.3 source/build identity and caller-local storage assumptions are documented at `crates/modsec/detector_abi.c`, `crates/modsec/src/detector.rs`, and `crates/modsec/vendor/libinjection/ORIGIN.md`; `build.rs` emits the selected C compiler arguments and compiles the listed pinned translation units. This maintenance boundary does not modify `t:urlDecode` results, URI parsing, form parsing, or `urlDecodeUni`, and does not claim an upstream blanket lifetime/concurrency warranty or exhaustive §6.4 clearance. The §6.4 affected objects and limits remain for independent reassessment. On current head `49be283480943013451f25d66e01f477899124c4`, `cargo test --workspace --locked` passed, including shared grouped phase1 (110 tests) and the explicit §2.1 GET/POST/GET case; no official suite was run.

### T-2459: default scalar-byte conversion

The original v3.0.17 records at zero-based ordinals 6 and 8 were read
individually from `test/test-cases/secrules-language-tests/transformations/urlDecodeUni.json`
in the local source archive (`/opt/modsecurity-v3.0.17.tar.gz`, SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`). Their
inputs and expectations remain unchanged. With the default mapping, native
`src/actions/transformations/url_decode_uni.cc` converts a `%uHHHH` scalar to
its low byte, with the special full-width ASCII adjustment for U+FF01–U+FF5E.
The Rust implementation previously preserved most scalars above U+00FF as
literal escape text and mapped only part of this range. Existing independent
native observations for these unchanged official inputs are recorded in
report #1340201 and Designer report 5847.

Regression command: `cargo test -p modsec --lib transformations::tests::url_decode_uni_narrows_unicode_scalars_to_the_low_byte --locked`.
This covers low-byte narrowing across U+1100/U+11FF and U+FF00/U+FF7F/U+FF80/
U+FFFF, the full-width endpoints, plus signs, Latin-1 and malformed/incomplete
escapes. Source-level native observation: v3.0.17 `url_decode_uni.cc`, lines
67–90 (default `x2c` conversion and full-width adjustment). Scope is only the
default scalar conversion; explicit per-ruleset Unicode maps and unrelated
transformations are unchanged. Native runtime was not separately invoked for
this task; this evidence uses the pinned unmodified source implementation.

#### T-2459 selected-record runtime comparison (2026-12-17)

Selected records are retained verbatim (JSON objects, unchanged `input` and
`output`) in `UNIT-TRANSFORM-001/urlDecodeUni-selected-records.json`. The
archive is `/opt/modsecurity-v3.0.17.tar.gz`, SHA-256
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; member
`modsecurity-v3.0.17/test/test-cases/secrules-language-tests/transformations/urlDecodeUni.json`,
member SHA-256 `677f81ecd7bc57a75367608eb4b91a391a3ff1c143a226bb780c0e3798ad7d88`.
Only ordinals 6 and 8 were extracted. Both are benign Unicode scalar conversion
sequences. Installed native runtime was `pkg-config --modversion modsecurity`
= `3.0.17`, linked with `-lmodsecurity`; Rust was this workspace's `modsec`
crate at the tested working revision.

Reproduction: feed each retained `input` byte string to
`modsecurity::actions::transformations::UrlDecodeUni::transform(value,
nullptr)` in a small C++ caller linked against `-lmodsecurity`, and to
`modsec::apply_transformations(input, &[Transformation::UrlDecodeUni])` in a
Rust caller; hex-encode the returned bytes. For this run, inputs were extracted
from the named member/ordinals with Python `tarfile`/`json`, native caller was
compiled using `g++ -std=c++17 -I/opt/modsecurity-3.0.17/src ... -lmodsecurity`,
and Rust caller was executed with `cargo run -p modsec --example
_measure_urluni --locked` (temporary example read stdin and hex-encoded the
public API result). The exact native output, Rust output, and fixture expected
bytes matched byte-for-byte:

| Ordinal | Input bytes | Expected/native/Rust bytes | Result |
|---:|---:|---:|---|
| 6 | 1537 | 257 | equal; expected SHA-256 `c927ef7fb9b31055e3ef2b50ebcb8015aaf52849fb3eb45652cd73559d412738` |
| 8 | 780 | 130 | equal; expected SHA-256 `4a8399861e9b78c8eeb1fd5390b31c84ee5b74da1497876b591b6be74d48802e` |

The retained full inputs and expectations allow independent reproduction. This
focused evidence covers only default `urlDecodeUni` ordinary scalar conversion
and these two source records; it does not cover explicit Unicode maps, other
transformations, or full official test suites. Existing normal/boundary/error
regressions remain in the crate tests. No unrelated transformation behavior is
claimed.

### T-2491: bounded ordinary Base64 component investigation

[BASE64-LINE-LAYOUT-001](BASE64-LINE-LAYOUT-001.md) records a separately
confirmed line-terminal-space discrepancy using 75 ordinary synthetic component
inputs, not official fixtures. Its local fix must not be interpreted as replay
or closure of the historical `base64Decode.json#5` adapter observation. That
row remains unconfirmed and requires its own authorized native comparison.

### T-2508: bounded ordinary Base64 follow-up

[Evidence and limits](T-2508-base64-ordinary/README.md)
([中文](T-2508-base64-ordinary/README.zh-CN.md)): only zero-based
`base64Decode.json#5` was inspected as inert data after release provenance
verification. Its non-layout escape spelling was not interpreted or replayed.
246 ordinary generated fruit-layout component comparisons agree with unmodified
3.0.17; no production correction is warranted in that bounded scope. These
comparisons do not reproduce or close the historical fixture observation.

### T-2790 strict Base64 NUL follow-up

[BASE64-NUL-PREFIX-001](BASE64-NUL-PREFIX-001.md) now preserves a direct
unmodified-v3.0.17 replay of original zero-based `base64Decode.json#5`,
its exact 25-byte conversion, baseline difference, safe engine correction,
component/public-transaction regressions and adjacent controls. Independent
revalidation/integration remain HELD; this does not close the parent UNIT scope.

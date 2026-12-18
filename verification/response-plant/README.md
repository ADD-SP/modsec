# Numeric response name counts and physical-case association (T-2673)

## Scope and result

Fresh author-side local public-API comparison at baseline
`dd33f44312c7eb75878142b81898e922a3695c55`, after merged #1272.
**No difference observed in this bounded scope.** No production repair is
justified by these inputs. This is not independent confirmation, exact replay of
unavailable original private inputs, or general compatibility proof. The two
historical Gap records remain open pending independent confirmation.

The same physical rules and TSV drive separate native C++ and Rust clients.
One ruleset is loaded once and reused for 33 synthetic GET transactions, each
with text/plain response headers, status 200 HTTP/1.1 and `garden pear` body.
Eleven ordered inputs are repeated at three attachment times: before phase 1,
between phases 1/2, and between phases 2/3. Rules observe phases 1/2/3/4:

- Actual numeric `&RESPONSE_HEADERS_NAMES:/^X-Plant$/ @ge 0`, separately from
  matched-name metadata; later rules read the count from TX.
- `RESPONSE_HEADERS:/^X-Plant$/ @streq pear`, with name/value logdata and TX.
- Literal response-value counts and total response-name counts as controls.
- Exact duplicate spelling in both value orders; `x-plant=pear;X-Plant=plum`
  and its reversed order; single, empty, lower-case-only, unrelated name,
  missing/fresh transactions, and repeat after absence.

For the duplicate/mixed-case inputs the numeric count is 2 after attachment;
for single/empty/lower-case it is 1; unrelated/missing is 0. Before attachment
it is 0. The `pear` predicate is present for both physical-case orders after
attachment and absent before attachment, for empty and missing inputs. Thus
adjacent phases and different physical spelling are explicitly distinguished;
this is not a repeat of the metadata-only count naming fix in #1272.
`summary.txt` is a convenience projection of actual native output, not another
source of expected results. Full streams in `actual/` are byte-for-byte equal
(33 transactions, 132 observed phase snapshots, 1870 lines each).

## Reproduction and provenance

```sh
sh verification/response-plant/reproduce.sh /tmp/response-plant
cargo test -p modsec --locked --test request_fields response_plant::numeric_name_counts_and_case_association_match_native_across_attachment_phases -- --exact
```

The native client checks runtime 3.0.17; script checks pkg-config 3.0.17 and
prints the Appendix A archive hash. Actual reference archive SHA-256:
`f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.
Runtime library resolves to `/usr/local/lib/libmodsecurity.so.3.0.17`.
No source modification, instrumentation or external traffic. Compiler commands
and rules/input are retained; native uses `-std=c++17 -Wall -Wextra -Werror`
and pkg-config flags, Rust uses locked dependencies and inherited settings.
rustc 1.100.1 (20ddd0171), Cargo 1.100.1 (3acc79c0c), nightly rustfmt
1.12.0-nightly (cb1dc3302d). No dependencies/features changed.

D/R records compare callback/retained rule IDs, messages, expanded logdata and
ordered tags, preserving association and order without normalization. Read rules
expose TX effects on both engines; Rust additionally checks public TX readback
including absent predicate slots. Native asserts successful phase returns;
Rust asserts Continue at each phase. No disruptive rule is used. No audit sink,
clock/random state, captures or persistent collections are configured. The
permanent regression lives in the existing request_fields test binary; no
additional test binary/linking unit was added. The example is only the offline
public-API reproduction client.

## Boundaries and inventory

Historical Gap text and #1272 discussion were inspected before choosing new
ordinary inputs. No prior suite archive or incident material was consumed.
Unchanged production semantics mean the evidence excludes a residual only for
this measured version/configuration. No conclusion for arbitrary selectors,
chains, multiMatch, exclusions/target updates, other operators, log rendering,
request/query/body collections or detector behavior. The original private full
source fixture is unavailable; no exact-source replay is claimed.

§6.4 delta inventory: no production file, dependency, unsafe block/function/impl,
FFI wrapper/contract, lifetime or ownership change. New verification-only C++
client calls native public interfaces; it is not linked into the Rust engine.
New Rust verification/test code uses only existing safe public API. No changed
production output can reach indirect unsafe consumers, because no production
behavior changed. No newly or indirectly affected project-authored unsafe object
identified in this delta; this inventory is not a Safety Agent conclusion.

Checks are recorded individually in CHECKS.md. Independent confirmation remains
pending; no historical root-cause repair or Gap closure is attributed here.

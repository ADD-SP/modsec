# T-3179 UNIT adapter boundaries

The unchanged Automake transformation registrations are replayed occurrence by
occurrence by `replay_automake_transformations.py`. Its public Rust seam is
`modsec::apply_transformations(input, &[Transformation]) -> Cow<[u8]>`; this is
an output-only API. It does not return the native UNIT transform function's
`ret` value. Calling a transform and observing output cannot establish that
distinct return value, so the 19 output observations remain useful while the
19 `ret` assertions remain explicitly unrepresented. Do not synthesize a
return status from output equality or fixture expectation.

The two libinjection operator fixture cases use `libinjection_override` in the
native UNIT harness. That key configures a harness fault injection and is not
part of the input to the Rust public operator API. The no-override paired
observations remain in `operator-no-override-results.json`; they are not
faithful observations for those two override-dependent occurrences. There is
no currently identified safe public/test-only injection seam that drives the
same condition through both implementations. Adding an imitation seam would
not provide the required equivalence and is deliberately excluded.

No native source, fixture, expectation, Rust production code, or private engine
state was changed or accessed to predetermine results. No uninitialized
conversion path was run. The precise outstanding items are therefore (a) the
two native harness override occurrences and (b) return-status observations for
the 19 otherwise safely replayed transform occurrences. Ordinary transform
output behavior is represented separately and must not be reported as complete
UNIT assertion coverage.

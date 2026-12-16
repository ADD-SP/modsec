# Intermediate named-count fixture load rejection

This retained author-side experiment replaced bare `&TX` counts with named
`&TX:seed` / `&TX:fruit` predicates, but retained `SecRule TX "@streq apple"`.
Unchanged native v3.0.17 loads and runs all seven physical files. Both Rust
endpoints reject six files at line 10 (`unsupported variable`) before transaction
execution; the public-comment minimal file has no whole-TX target and does load.
All exact configs/input, native source and results, Rust public-client source,
actual checked-out revisions, commands, exits, stdout and stderr are retained.
No error was hidden or interpreted as a runtime result.

The final both-load paired subset in `../paired-named-count/` removes only that
unsupported whole-TX rule and retains named-key count/readback, conditional,
message and transaction controls. Original native whole-TX count and matching
evidence remains in the parent `raw/` fixtures/results. Neither result set is
independent verification.

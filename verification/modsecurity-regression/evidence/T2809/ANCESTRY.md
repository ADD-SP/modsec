# PR #1360 ancestry and integration follow-up

The initial published head was `11b8dc01bf9433c8cfb14690ad08a3793e75229b`.
Its actual Git merge-base with the reported PR base
`be2847dcc4b1294b7461e124f4f28122ef41f6be` is
`44ccd12406e7d321eedbd58e27714ca4a108b81d`.
`git diff be2847dcc..11b8dc01b` is a two-tip tree comparison, **not** the
contribution of the branch. It shows intervening main additions as apparent
removals. `git diff be2847dcc...11b8dc01b` instead shows the 27-file T2809
contribution: attachment API/tests/docs, REG runner/admission/tests and retained
evidence/gaps. It contains no audit-H or concurrent-audit implementation removal.
Audit H was added on the other ancestry by `9c407c811` and is retained.

To eliminate ambiguity and check actual integration, this branch merges main
`805fc99e3aa21e535d4261e0041a30a066767040`. All audit implementation, tests,
documentation and residual records from main are preserved without modification.
The three textual conflicts were in `PAIRED.md`, its Chinese counterpart and
`test_paired.py`: retain both execution and observation documentation, retain the
new observation controls, and retain T2809's successful five-phase host
continuation expectation. The auto-merged client retains main's observation
contract and T2809's body attachment call. No assertion is removed or weakened.

The earlier paired corpus and minimized evidence remain historical results at
the recorded implementation revision, not new measurements of the integrated
tree. In particular, the newer observation scorer handles redirect metadata as
not asserted by the original harness. Historical assertion totals are not
silently reinterpreted as current results. No Gap is closed.

Reproduction of the ancestry finding:

```sh
git merge-base 11b8dc01bf9433c8cfb14690ad08a3793e75229b be2847dcc4b1294b7461e124f4f28122ef41f6be
git diff --stat be2847dcc4b1294b7461e124f4f28122ef41f6be...11b8dc01bf9433c8cfb14690ad08a3793e75229b
git diff --stat be2847dcc4b1294b7461e124f4f28122ef41f6be 11b8dc01bf9433c8cfb14690ad08a3793e75229b
```

No dependencies or lockfile versions are added or upgraded. T2809's direct and
indirect affected inventory is unchanged: safe `Transaction::attach_request_body`,
`Request::with_request_body`, `Transaction::observe_host_state`, and unchanged
composed native detector/GEO consumers. There are no newly invariant-affected
unsafe functions, safe wrappers containing unsafe, unsafe impls or Rust FFI
contracts. This merge does not modify main's audit implementation or its native
contracts. Existing exact-head independent conclusions require reassessment for
the integrated revision; this note is not approval or Safety evidence.

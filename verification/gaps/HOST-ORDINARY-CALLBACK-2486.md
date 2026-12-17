# HOST-ORDINARY-CALLBACK-2486

- Category: investigation (bounded compatibility exclusion).
- Status: no discrepancy observed in author measurement; independent review pending.
- Found/tested baseline: `63b1e3678b3f7fd4d1f9995f4a6f01494908e547`.
- Scope: ordinary `REQUEST_METHOD @streq GET` pass/log and pass/nolog rules,
  phases 1, 2 and 5, message `apple`, audit engine Off, GET/POST/GET transactions.
- Expected/native actual: logged IDs 248601, 248603, 248605 reach the host callback
  and native retained messages in phase order; nolog IDs never appear. The miss
  transaction has neither stream; the final fresh GET has the original streams.
- Rust actual: same IDs, phases, message values and ordered streams through
  `Observer::on_log_delivery`, `messages()`/`message_contexts()` and
  `retained_messages()`. Every phase returns Continue (native returns 1);
  native intervention is absent. No production correction is needed in this scope.
- Evidence/reproduction: [ordinary host observation](../ordinary-host-observation/README.md),
  its shared exact input `fruit.conf`, public clients and raw evidence directory.
- Permanent regressions: `message_logging::ordinary_host_observation` (three tests),
  including fresh transaction identity, repeated finalization, all-nolog boundary,
  malformed phase rejection, rule/phase/occurrence association and message contents.
- Limits: no audit serializer, sink I/O, arbitrary logging policy, disruptive rule,
  chain, phases 3/4, official corpus or general compatibility claim. No instrumentation.
  A callback and retained record are measured independently, not inferred from each other.

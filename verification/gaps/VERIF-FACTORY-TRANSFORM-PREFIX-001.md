# VERIF-FACTORY-TRANSFORM-PREFIX-001

- Category: verification failure
- Status: open; bypassed by the scoped T-2759 ordinary execution client
- Discovery revision: 587472508f4783142e00953a382eb5bd740cf3c1
- Scope: `modsec-unit-replay`'s `factory-transform-*` request branch only.

`factory-transform-` has 18 bytes, but `src/main.rs` passes `fields[0][17..]`
to the factory binding resolver. For `factory-transform-lowercase`, the
resolver therefore sees `-lowercase` and resolves the generic base component,
returning unchanged bytes. This invalidates observations from that branch as
observations of the requested named component. It does not affect the separate
`transform-*` branch or production engine.

Reproduce on the discovery revision:

```sh
printf 'factory-transform-lowercase\t50656172\ntransform-lowercase\t50656172\n' |
  cargo run --locked --quiet -p modsec-unit-replay
# actual lines: 50656172, 70656172; expected named lowercase: 70656172
```

T-2759 does not edit shared bridge files. Its narrowly admitted five concrete
names use `transform-*`; native observations come from the unchanged native
client, never the binding model. All other original fixtures remain held.
A bridge fix and independent revalidation of affected historical evidence are
separate follow-up work; this record does not close the defect.

## T-2776 follow-up

Merged #1323 corrects the prefix; T-2776 uses the corrected factory route on
baseline 41cff9b5c. Real-client KATs and 380 original transformation occurrences
were re-executed (job-0000000000004802). See TRANSFORMATION-EXECUTION.md for
results and explicit HELD scope. This supersedes the narrow client's execution
boundary, not historical observations or untested historical evidence.

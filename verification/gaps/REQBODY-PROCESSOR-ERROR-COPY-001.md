# REQBODY-PROCESSOR-ERROR-COPY-001

- Category: semantic difference.
- Status: fixed in design-side tests; independent verification pending. Do not close on self-test.
- Task: T-2757; split from REQBODY-PROCESSOR-ERROR-001 / T-2741.
- Discovery revision: `577f0190215d9a3e0a09a4927f124c027159595a`.
- Historical integrated observation: `4bff7b2dfb254bfbd2fd28c54f1949606c565c62`; not re-executed here.
- Exact inputs, minimal counterexample family and public clients: `verification/processor-error-copy/`.
- Minimal measured case: JSON `{}`, POST `/fruit?q=plum`, explicit JSON processor, phase-2 `setvar:tx.single=%{REQBODY_PROCESSOR_ERROR}`. Native direct/logdata and TX copy are both `0`; Rust direct/logdata is `0`, TX copy empty. The permanent matrix also measures ordinary valid JSON at/exceeding the argument limit, text/plain, forms, fresh transactions, case-insensitive macro spelling, independent and repeated assignments, predicates, and phases 1–5.
- Failure evidence: `before.stdout`, `native.stdout`, `before-test.*`, `before-comparison.*` in that directory. No native instrumentation or external traffic.
- Root cause: state.rs's retained/setvar expansion dispatch handles REQBODY_ERROR but not REQBODY_PROCESSOR_ERROR. Its fallback request-only resolver lacks transaction-local processor status and yields empty. Direct/logdata evaluation already supplies the status.
- Repair commit: `0fd246d7d` (full SHA in Git history). All 35 paired case/phases now agree; affected suite: 118 passed.
- Repair: expand this scalar from its distinct transaction-local optional processor outcome, retaining unset versus false versus true. Do not alias to REQBODY_ERROR or change any body producer.
- Exclusions/held: XML, multipart, malformed syntax/bodies, no-files/size policy branches, cross-persistent collections, historical SHA re-execution and other unmeasured behavior. Form REQBODY_ERROR producer is separate T-2758.
- Closure requires independent verification on the published fix head and permanent regression. This record is intentionally separate from the parent gap.

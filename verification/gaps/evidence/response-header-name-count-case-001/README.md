# Count-name paired evidence archive

`response-header-name-count-case-001.tar.gz` is the source-only evidence bundle
for the paired count comparison. Its SHA-256 is
`d065dce4dda90500e67cb007c260e7ebf741fb2d62cf334b1a2a9f23146c694e`.
The source archive is preserved intact; it includes public fixture material,
both consumers, raw results and command/version records. See the linked Gap
record for measured conclusions and limitations.

## Exact PR-head replay

The original archive above records the historical replay from a different
checkout and is not evidence for the exact submitted revision. That checkout
was not source-equivalent to PR #976. A separate source-only exact-head replay
is retained in [`../response-header-name-count-case-001-exact-head.tar.gz`](../response-header-name-count-case-001-exact-head.tar.gz),
also available as artifact `e55974ea-87ce-4518-abb3-86d47d6d0cbb`, SHA-256
`3432b15a767be105fcc630a0fedb235bde63fcbdecb28fbbbc580c3e299c961e`. It freshly
built the Rust client against `e4be1b5857479c66be7547bc3bca6713af81cdf4` and
reported 39/39 ordered MSG/TX snapshots equal, including all five lowercase
name count observations. The artifact retains source/blob provenance, fixture
identity, raw streams, versions, commands and build results. This is
participating-designer evidence; independent confirmation remains outstanding.

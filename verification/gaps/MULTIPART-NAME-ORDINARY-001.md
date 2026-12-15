# Ordinary multipart text-part names: MULTIPART-NAME-ORDINARY-001

- **Category/status:** compatibility behavior under native comparison; Rust regression added, independent native measurement is pending.
- **Scope:** valid synthetic `multipart/form-data` body containing ordinary text fields only. No files, uploads, malformed encodings, or other processors.
- **Discovered at:** `9652044bf66206e2249b851ccbe7919e05a0e6b6`.
- **Rust observation:** the public API regression uses four text fields (`apple=peach`, `banana=` (empty), `apple=pear`, `cherry=plum`). A phase-2 bare `&MULTIPART_NAME` count matches four names, keyed `apple` count matches two repeated names, absent `plum` count matches zero, and keyed `banana` count matches one despite its empty value. A phase-1 bare count is zero before body processing; subsequent phase-3 rules read back the phase-2 count. An independent fresh transaction processes no multipart body and continues.
- **Reproduction:** `cargo test -p modsec --test multipart_names --locked`.
- **Native v3.0.17:** no native conclusion recorded yet. The earlier referenced artifact was inaccessible to the author and reviewer; comparison remains necessary before this entry can state expected native behavior or the Rust support scope can be treated as measured.
- **Independent recheck:** pending.

# T-3039: Appendix A offline host profile preparation

Status: preparation evidence only; **not** a successful CRS load or compatibility result.

## Provenance and integrity

Reference root: `/opt/crs-reference`. `python3 /opt/crs-reference/verify.py` reported `Verified 1426 reference files. No suite execution or compatibility claim.` Its runtime/header evidence is v3.0.17 and resolves `/usr/local/lib/libmodsecurity.so.3`. `profile.json` identifies CRS 4.31.0 commit `af4996c059bb1bdfc269f685b5c816d33027f242`, archive SHA-256 `e3e97e79466a68fac2648ed9058c8780bc87be28b084322fa53886ffd5567ce0`, go-ftw 2.3.0, Albedo 0.3.0 and the pinned host image. Verification checked the complete reference manifest (1426 files). `.git` provenance for unpacked source is not established by the manifest alone; archive/profile hashes provide the available provenance.

## Observed host configuration and order

The recorded nginx configuration enables ModSecurity and names `/etc/modsecurity.d/setup.conf` as its rules file. `oracle-load.txt` records 872 local rules and zero inline/remote rules. The supplied host `setup.conf` is not a complete copy of its final effective contents: it references the files copied/installed by entrypoint processing and rules configured at startup. The recorded source file `modsecurity.conf` says `SecRuleEngine DetectionOnly`. This literal directive is authoritative; `BLOCKING_PARANOIA=4` is a CRS transaction paranoia threshold, not an instruction to change the ModSecurity engine to `On`.

The relevant startup sequence from the ordered entrypoint filenames is: template processing (20), config copying (90), plugin activation (94), then CRS setup mutation (95); nginx subsequently reads `setup.conf`. Within CRS loading the source topology is base ModSecurity configuration, override, CRS setup, plugin config/before files, CRS rules, and plugin after files. Exact effective order and expanded bytes must be obtained from the pinned installed configuration before claiming reproducibility; this report does not invent missing include targets.

`95-configure-rules.sh` is not executed here. Its tracked `configure-rules.v4.conf` applies `BLOCKING_PARANOIA=4` to CRS rule 900000, and sets other CRS variables from environment; it can rewrite `SecDefaultAction`, substitute `MODSEC_TAG`, and append test marker rule 999999. Therefore the unmodified `crs-setup.conf` is not itself the effective setup. Files under `host/entrypoint.d/` are read as source only, not executed.

## Explicit unresolved inputs / next implementation gate

The profile records many environment values, but does not by itself prove which were present at process startup, which variables were substituted into templates, or the exact plugin/template source files as expanded. The startup edits (including rule substitutions and marker) and final expanded include graph are not reconstructed in this preparation. Do not treat an absent variable as empty, infer engine mode from CRS blocking paranoia, or claim a valid loaded CRS profile until the remaining values/files are mapped and a real load receipt is recorded. `oracle-load.txt` reports aggregate load count only and no first rejection. Feeding both public clients and obtaining the first actual load rejection remains pending.

## Commands and results

- `python3 /opt/crs-reference/verify.py` — passed reference integrity check (1426 files) and identified pristine local v3.0.17 runtime; this is not a ruleset load.
- Read-only inspection of `profile.json`, `SHA256SUMS`, `host/oracle-{version,link,load,nginx}.txt`, `host/entrypoint.d/{90-copy-modsecurity-config.sh,95-configure-rules.sh,configure-rules.v4.conf}`, and `host/modsecurity/{modsecurity.conf,modsecurity-override.conf,crs-setup.conf,setup.conf}` — confirmed the statements above.
- No arbitrary script execution, remote access, producer conversion, or traffic was performed. No native/Rust CRS load KAT result is claimed.

Changed unsafe/FFI impact: none. Scope: evidence/documentation only; no engine or client code changed.

# Locked dependency publication-age evidence

Checked against the official crates.io version API on 2026-12-13 UTC. The dates below are the API's `version.created_at` values. Each locked registry crate predates the check by more than the required 336 hours. The tool is private and does not publish package metadata.

| Crate | Version | crates.io published (UTC) |
|---|---:|---|
| arraydeque | 0.5.1 | 2023-02-05T09:45:24.217513Z |
| cfg-if | 1.0.5 | 2026-09-16T17:36:11.278420Z |
| core_detect | 1.0.0 | 2021-05-09T16:36:07.524627Z |
| encoding_rs | 0.8.44 | 2026-10-30T14:56:20.787583Z |
| foldhash | 0.1.5 | 2025-03-15T20:10:19.156505Z |
| hashbrown | 0.15.5 | 2025-08-07T23:58:32.116553Z |
| hashlink | 0.10.0 | 2024-12-09T11:48:51.357012Z |
| itoa | 0.4.8 | 2021-08-22T05:23:32.920419Z |
| multiversion_no_op | 1.0.0 | 2026-07-30T13:20:49.233526Z |
| proc-macro2 | 1.0.107 | 2026-07-19T00:18:25.189787Z |
| quote | 1.0.47 | 2026-07-19T00:16:57.083778Z |
| rustversion | 1.0.23 | 2026-07-07T02:10:26.015429Z |
| ryu | 0.2.8 | 2019-05-02T00:29:22.418047Z |
| scopeguard | 1.2.0 | 2023-07-17T13:47:53.232324Z |
| serde | 1.0.228 | 2025-09-27T16:51:35.265429Z |
| serde_core | 1.0.228 | 2025-09-27T16:51:25.163769Z |
| serde_derive | 1.0.228 | 2025-09-27T16:51:16.528484Z |
| serde_json | 1.0.28 | 2018-09-19T05:03:12.663178Z |
| simdutf8 | 0.1.5 | 2024-09-22T09:18:22.610907Z |
| syn | 2.0.119 | 2026-07-15T00:23:48.828241Z |
| unicode-ident | 1.0.27 | 2026-10-12T04:20:27.796258Z |
| yaml-rust2 | 0.10.4 | 2025-09-14T21:15:29.677653Z |

Reproduce with crates.io `GET /api/v1/crates/{crate}/{version}` and compare `version.created_at` to the check time. Security/metadata checks run separately: `cargo audit` (no advisories reported) and `cargo deny check` (advisories, bans, licenses, sources all pass). No advisory exceptions are configured.

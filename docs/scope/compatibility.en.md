# Compatibility implementation checklist

[中文](compatibility.zh-CN.md)

## Authority and interpretation

Target: unmodified ModSecurity **v3.0.17**; first integration milestone: OWASP CRS **v4.31.0**, commit `af4996c059bb1bdfc269f685b5c816d33027f242`. Actual reference behavior overrides documentation. This is a planning inventory, **not a support claim**. Every unchecked item is pending implementation and independent evidence, including entries unused by CRS and syntax rejected by the reference.

Source anchors: [scanner](https://github.com/owasp-modsecurity/ModSecurity/blob/v3.0.17/src/parser/seclang-scanner.ll), [grammar](https://github.com/owasp-modsecurity/ModSecurity/blob/v3.0.17/src/parser/seclang-parser.yy), `src/{variables,operators,actions}`, `src/actions/transformations`, `src/transaction.cc`, `src/request_body_processor`, `configure.ac`, and `build/*.m4` from the official release. Scanner inventory includes compatibility/unsupported spellings; grammar productions and execution code must be consulted before assigning semantics. The online reference manual is explanatory, not a version-pinned acceptance oracle.

CRS column: number of distinct files with a case-insensitive, identifier-bounded **text occurrence**, including comments, in `rules/*.conf` and `crs-setup.conf.example` only. It is a conservative prioritization hint, **not parsed usage or execution coverage**; zero does not mean out of scope. Aliases are separate rows. Transformations carry `t:`, operators carry `@`, and `ctl:` sub-actions are separate entries. All rows start pending.

## Completion contract

- [ ] For each row, record implementation owner, tests, reference build/configuration, tested SHA, evidence and unresolved differences before marking complete.
- [ ] Match whole-rule loading acceptance/rejection, error category and effective configuration; test legal/illegal values, quoting, case, escapes, continuations, comments, includes, relative paths, defaults, updates and duplicate IDs.
- [ ] Compare phase results/errors, early termination, matches/captures, later-rule readable values, action order, intervention parameters, logs and cross-transaction persistence; equal HTTP status alone is insufficient.
- [ ] Cover variable selectors, collection keys/regexes, exclusions, counts, macro expansion, missing/empty/binary values, negated and implicit-regex operators, transformation ordering/reset/cache/multiMatch and chains/skip/markers.
- [ ] Preserve original official/CRS test inputs and expectations; distinguish test pass from behavioral compatibility and record reference deviations or adapter failures separately.
- [ ] Use isolated local fixtures and synthetic traffic only; retain raw observations, normalization rules and minimized historical counterexamples. Do not compare internal token/AST identity.

## Enumerated surface

### Directives (83)

| Pending | Name | CRS files |
| --- | --- | ---: |
| [ ] | `Include` | 8 |
| [ ] | `SecAction` | 5 |
| [ ] | `SecArgumentSeparator` | 0 |
| [ ] | `SecArgumentsLimit` | 1 |
| [ ] | `SecAuditEngine` | 1 |
| [ ] | `SecAuditLog` | 1 |
| [ ] | `SecAuditLog2` | 0 |
| [ ] | `SecAuditLogDirMode` | 0 |
| [ ] | `SecAuditLogFileMode` | 0 |
| [ ] | `SecAuditLogFormat` | 0 |
| [ ] | `SecAuditLogParts` | 0 |
| [ ] | `SecAuditLogPrefix` | 0 |
| [ ] | `SecAuditLogRelevantStatus` | 0 |
| [ ] | `SecAuditLogStorageDir` | 0 |
| [ ] | `SecAuditLogType` | 0 |
| [ ] | `SecCacheTransformations` | 0 |
| [ ] | `SecChrootDir` | 0 |
| [ ] | `SecCollectionTimeout` | 0 |
| [ ] | `SecComponentSignature` | 1 |
| [ ] | `SecConnEngine` | 0 |
| [ ] | `SecConnReadStateLimit` | 0 |
| [ ] | `SecConnWriteStateLimit` | 0 |
| [ ] | `SecContentInjection` | 0 |
| [ ] | `SecCookieFormat` | 1 |
| [ ] | `SecCookieV0Separator` | 0 |
| [ ] | `SecDataDir` | 0 |
| [ ] | `SecDebugLog` | 1 |
| [ ] | `SecDebugLogLevel` | 0 |
| [ ] | `SecDefaultAction` | 1 |
| [ ] | `SecDisableBackendCompression` | 0 |
| [ ] | `SecGeoLookupDb` | 0 |
| [ ] | `SecGsbLookupDb` | 0 |
| [ ] | `SecGuardianLog` | 0 |
| [ ] | `SecHashEngine` | 0 |
| [ ] | `SecHashKey` | 0 |
| [ ] | `SecHashMethodPm` | 0 |
| [ ] | `SecHashMethodRx` | 0 |
| [ ] | `SecHashParam` | 0 |
| [ ] | `SecHttpBlKey` | 0 |
| [ ] | `SecInterceptOnError` | 0 |
| [ ] | `SecMarker` | 24 |
| [ ] | `SecParseXmlIntoArgs` | 0 |
| [ ] | `SecPcreMatchLimit` | 0 |
| [ ] | `SecPcreMatchLimitRecursion` | 0 |
| [ ] | `SecRemoteRules` | 0 |
| [ ] | `SecRemoteRulesFailAction` | 0 |
| [ ] | `SecRequestBodyAccess` | 2 |
| [ ] | `SecRequestBodyInMemoryLimit` | 0 |
| [ ] | `SecRequestBodyJsonDepthLimit` | 0 |
| [ ] | `SecRequestBodyLimit` | 0 |
| [ ] | `SecRequestBodyLimitAction` | 0 |
| [ ] | `SecRequestBodyNoFilesLimit` | 0 |
| [ ] | `SecResponseBodyAccess` | 1 |
| [ ] | `SecResponseBodyLimit` | 0 |
| [ ] | `SecResponseBodyLimitAction` | 0 |
| [ ] | `SecResponseBodyMimeType` | 0 |
| [ ] | `SecResponseBodyMimeTypesClear` | 0 |
| [ ] | `SecRule` | 27 |
| [ ] | `SecRuleEngine` | 1 |
| [ ] | `SecRuleInheritance` | 0 |
| [ ] | `SecRulePerfTime` | 0 |
| [ ] | `SecRuleRemoveById` | 0 |
| [ ] | `SecRuleRemoveByMsg` | 0 |
| [ ] | `SecRuleRemoveByTag` | 0 |
| [ ] | `SecRuleScript` | 0 |
| [ ] | `SecRuleUpdateActionById` | 2 |
| [ ] | `SecRuleUpdateTargetById` | 2 |
| [ ] | `SecRuleUpdateTargetByMsg` | 0 |
| [ ] | `SecRuleUpdateTargetByTag` | 0 |
| [ ] | `SecSensorId` | 0 |
| [ ] | `SecServerSignature` | 0 |
| [ ] | `SecStatusEngine` | 0 |
| [ ] | `SecStreamInBodyInspection` | 0 |
| [ ] | `SecStreamOutBodyInspection` | 0 |
| [ ] | `SecTmpDir` | 0 |
| [ ] | `SecTmpSaveUploadedFiles` | 0 |
| [ ] | `SecUnicodeMapFile` | 0 |
| [ ] | `SecUploadDir` | 0 |
| [ ] | `SecUploadFileLimit` | 0 |
| [ ] | `SecUploadFileMode` | 0 |
| [ ] | `SecUploadKeepFiles` | 0 |
| [ ] | `SecWebAppId` | 0 |
| [ ] | `SecXmlExternalEntity` | 0 |

### Variables (109)

| Pending | Name | CRS files |
| --- | --- | ---: |
| [ ] | `ARGS` | 13 |
| [ ] | `ARGS_COMBINED_SIZE` | 1 |
| [ ] | `ARGS_GET` | 1 |
| [ ] | `ARGS_GET_NAMES` | 1 |
| [ ] | `ARGS_NAMES` | 12 |
| [ ] | `ARGS_POST` | 0 |
| [ ] | `ARGS_POST_NAMES` | 0 |
| [ ] | `AUTH_TYPE` | 1 |
| [ ] | `DURATION` | 0 |
| [ ] | `ENV` | 3 |
| [ ] | `FILES` | 9 |
| [ ] | `FILES_COMBINED_SIZE` | 1 |
| [ ] | `FILES_NAMES` | 3 |
| [ ] | `FILES_SIZES` | 0 |
| [ ] | `FILES_TMP_CONTENT` | 0 |
| [ ] | `FILES_TMPNAMES` | 0 |
| [ ] | `FULL_REQUEST` | 0 |
| [ ] | `FULL_REQUEST_LENGTH` | 0 |
| [ ] | `GEO` | 0 |
| [ ] | `GLOBAL` | 6 |
| [ ] | `HIGHEST_SEVERITY` | 0 |
| [ ] | `INBOUND_DATA_ERROR` | 0 |
| [ ] | `IP` | 8 |
| [ ] | `MATCHED_VAR` | 15 |
| [ ] | `MATCHED_VAR_NAME` | 19 |
| [ ] | `MATCHED_VARS` | 5 |
| [ ] | `MATCHED_VARS_NAMES` | 0 |
| [ ] | `MODSEC_BUILD` | 0 |
| [ ] | `MSC_PCRE_ERROR` | 0 |
| [ ] | `MSC_PCRE_LIMITS_EXCEEDED` | 0 |
| [ ] | `MULTIPART_BOUNDARY_QUOTED` | 0 |
| [ ] | `MULTIPART_BOUNDARY_WHITESPACE` | 0 |
| [ ] | `MULTIPART_CRLF_LF_LINES` | 0 |
| [ ] | `MULTIPART_DATA_AFTER` | 0 |
| [ ] | `MULTIPART_DATA_BEFORE` | 0 |
| [ ] | `MULTIPART_DUPLICATE_PART_HEADER` | 0 |
| [ ] | `MULTIPART_FILE_LIMIT_EXCEEDED` | 0 |
| [ ] | `MULTIPART_FILENAME` | 0 |
| [ ] | `MULTIPART_FILENAME_CHARSET` | 0 |
| [ ] | `MULTIPART_FILENAME_LANGUAGE` | 0 |
| [ ] | `MULTIPART_HEADER_FOLDING` | 0 |
| [ ] | `MULTIPART_INVALID_HEADER_FOLDING` | 0 |
| [ ] | `MULTIPART_INVALID_PART` | 0 |
| [ ] | `MULTIPART_INVALID_QUOTING` | 0 |
| [ ] | `MULTIPART_LF_LINE` | 0 |
| [ ] | `MULTIPART_MISSING_SEMICOLON` | 0 |
| [ ] | `MULTIPART_NAME` | 0 |
| [ ] | `MULTIPART_PART_HEADERS` | 1 |
| [ ] | `MULTIPART_SEMICOLON_MISSING` | 0 |
| [ ] | `MULTIPART_STRICT_ERROR` | 0 |
| [ ] | `MULTIPART_UNMATCHED_BOUNDARY` | 0 |
| [ ] | `OUTBOUND_DATA_ERROR` | 0 |
| [ ] | `PATH_INFO` | 0 |
| [ ] | `QUERY_STRING` | 2 |
| [ ] | `REMOTE_ADDR` | 2 |
| [ ] | `REMOTE_HOST` | 0 |
| [ ] | `REMOTE_PORT` | 0 |
| [ ] | `REMOTE_USER` | 0 |
| [ ] | `REQBODY_ERROR` | 0 |
| [ ] | `REQBODY_ERROR_MSG` | 0 |
| [ ] | `REQBODY_PROCESSOR` | 2 |
| [ ] | `REQBODY_PROCESSOR_ERROR` | 0 |
| [ ] | `REQBODY_PROCESSOR_ERROR_MSG` | 0 |
| [ ] | `REQUEST_BASENAME` | 2 |
| [ ] | `REQUEST_BODY` | 5 |
| [ ] | `REQUEST_BODY_LENGTH` | 1 |
| [ ] | `REQUEST_COOKIES` | 10 |
| [ ] | `REQUEST_COOKIES_NAMES` | 9 |
| [ ] | `REQUEST_FILENAME` | 11 |
| [ ] | `REQUEST_HEADERS` | 14 |
| [ ] | `REQUEST_HEADERS_NAMES` | 2 |
| [ ] | `REQUEST_LINE` | 4 |
| [ ] | `REQUEST_METHOD` | 2 |
| [ ] | `REQUEST_PROTOCOL` | 1 |
| [ ] | `REQUEST_URI` | 3 |
| [ ] | `REQUEST_URI_RAW` | 3 |
| [ ] | `RESOURCE` | 3 |
| [ ] | `RESPONSE_BODY` | 7 |
| [ ] | `RESPONSE_CONTENT_LENGTH` | 0 |
| [ ] | `RESPONSE_CONTENT_TYPE` | 0 |
| [ ] | `RESPONSE_HEADERS` | 1 |
| [ ] | `RESPONSE_HEADERS_NAMES` | 0 |
| [ ] | `RESPONSE_PROTOCOL` | 0 |
| [ ] | `RESPONSE_STATUS` | 2 |
| [ ] | `RULE` | 22 |
| [ ] | `SERVER_ADDR` | 0 |
| [ ] | `SERVER_NAME` | 0 |
| [ ] | `SERVER_PORT` | 0 |
| [ ] | `SESSION` | 5 |
| [ ] | `SESSIONID` | 1 |
| [ ] | `STATUS` | 5 |
| [ ] | `STATUS_LINE` | 0 |
| [ ] | `TIME` | 4 |
| [ ] | `TIME_DAY` | 0 |
| [ ] | `TIME_EPOCH` | 0 |
| [ ] | `TIME_HOUR` | 0 |
| [ ] | `TIME_MIN` | 0 |
| [ ] | `TIME_MON` | 0 |
| [ ] | `TIME_SEC` | 0 |
| [ ] | `TIME_WDAY` | 0 |
| [ ] | `TIME_YEAR` | 0 |
| [ ] | `TX` | 26 |
| [ ] | `UNIQUE_ID` | 1 |
| [ ] | `URLENCODED_ERROR` | 0 |
| [ ] | `USER` | 11 |
| [ ] | `USERID` | 0 |
| [ ] | `WEBAPPID` | 0 |
| [ ] | `WEBSERVER_ERROR_LOG` | 0 |
| [ ] | `XML` | 13 |

### Operators (39)

| Pending | Name | CRS files |
| --- | --- | ---: |
| [ ] | `@beginsWith` | 2 |
| [ ] | `@contains` | 4 |
| [ ] | `@containsWord` | 0 |
| [ ] | `@detectSQLi` | 1 |
| [ ] | `@detectXSS` | 1 |
| [ ] | `@endsWith` | 4 |
| [ ] | `@eq` | 8 |
| [ ] | `@fuzzyHash` | 0 |
| [ ] | `@ge` | 4 |
| [ ] | `@geoLookup` | 0 |
| [ ] | `@gsbLookup` | 0 |
| [ ] | `@gt` | 5 |
| [ ] | `@inspectFile` | 0 |
| [ ] | `@ipMatch` | 1 |
| [ ] | `@ipMatchF` | 0 |
| [ ] | `@ipMatchFromFile` | 0 |
| [ ] | `@le` | 0 |
| [ ] | `@lt` | 24 |
| [ ] | `@pm` | 4 |
| [ ] | `@pmf` | 0 |
| [ ] | `@pmFromFile` | 11 |
| [ ] | `@rbl` | 0 |
| [ ] | `@rsub` | 0 |
| [ ] | `@rx` | 24 |
| [ ] | `@rxGlobal` | 0 |
| [ ] | `@streq` | 4 |
| [ ] | `@strmatch` | 0 |
| [ ] | `@unconditionalMatch` | 2 |
| [ ] | `@validateByteRange` | 2 |
| [ ] | `@validateDTD` | 0 |
| [ ] | `@validateHash` | 0 |
| [ ] | `@validateSchema` | 0 |
| [ ] | `@validateUrlEncoding` | 1 |
| [ ] | `@validateUtf8Encoding` | 1 |
| [ ] | `@verifyCC` | 0 |
| [ ] | `@verifyCPF` | 0 |
| [ ] | `@verifySSN` | 0 |
| [ ] | `@verifySVNR` | 0 |
| [ ] | `@within` | 5 |

### Transformations (38)

| Pending | Name | CRS files |
| --- | --- | ---: |
| [ ] | `t:base64Decode` | 1 |
| [ ] | `t:base64DecodeExt` | 0 |
| [ ] | `t:base64Encode` | 0 |
| [ ] | `t:cmdLine` | 3 |
| [ ] | `t:compressWhitespace` | 2 |
| [ ] | `t:cssDecode` | 1 |
| [ ] | `t:escapeSeqDecode` | 1 |
| [ ] | `t:hexDecode` | 0 |
| [ ] | `t:hexEncode` | 1 |
| [ ] | `t:htmlEntityDecode` | 4 |
| [ ] | `t:jsDecode` | 3 |
| [ ] | `t:length` | 1 |
| [ ] | `t:lowercase` | 8 |
| [ ] | `t:md5` | 0 |
| [ ] | `t:none` | 27 |
| [ ] | `t:normalisePath` | 0 |
| [ ] | `t:normalisePathWin` | 0 |
| [ ] | `t:normalizePath` | 2 |
| [ ] | `t:normalizePathWin` | 1 |
| [ ] | `t:parityEven7bit` | 0 |
| [ ] | `t:parityOdd7bit` | 0 |
| [ ] | `t:parityZero7bit` | 0 |
| [ ] | `t:removeComments` | 0 |
| [ ] | `t:removeCommentsChar` | 1 |
| [ ] | `t:removeNulls` | 4 |
| [ ] | `t:removeWhitespace` | 7 |
| [ ] | `t:replaceComments` | 3 |
| [ ] | `t:replaceNulls` | 0 |
| [ ] | `t:sha1` | 1 |
| [ ] | `t:sqlHexDecode` | 0 |
| [ ] | `t:trim` | 0 |
| [ ] | `t:trimLeft` | 0 |
| [ ] | `t:trimRight` | 0 |
| [ ] | `t:uppercase` | 0 |
| [ ] | `t:urlDecode` | 0 |
| [ ] | `t:urlDecodeUni` | 12 |
| [ ] | `t:urlEncode` | 0 |
| [ ] | `t:utf8toUnicode` | 4 |

### Actions (56)

| Pending | Name | CRS files |
| --- | --- | ---: |
| [ ] | `accuracy` | 0 |
| [ ] | `allow` | 6 |
| [ ] | `append` | 1 |
| [ ] | `auditlog` | 2 |
| [ ] | `block` | 23 |
| [ ] | `capture` | 22 |
| [ ] | `chain` | 16 |
| [ ] | `ctl:auditEngine` | 1 |
| [ ] | `ctl:auditLogParts` | 0 |
| [ ] | `ctl:forceRequestBodyVariable` | 2 |
| [ ] | `ctl:parseXmlIntoArgs` | 0 |
| [ ] | `ctl:requestBodyAccess` | 0 |
| [ ] | `ctl:requestBodyProcessor` | 2 |
| [ ] | `ctl:ruleEngine` | 0 |
| [ ] | `ctl:ruleRemoveById` | 2 |
| [ ] | `ctl:ruleRemoveByTag` | 2 |
| [ ] | `ctl:ruleRemoveTargetById` | 0 |
| [ ] | `ctl:ruleRemoveTargetByTag` | 1 |
| [ ] | `deny` | 7 |
| [ ] | `deprecatevar` | 0 |
| [ ] | `drop` | 3 |
| [ ] | `exec` | 6 |
| [ ] | `expirevar` | 0 |
| [ ] | `id` | 28 |
| [ ] | `initcol` | 1 |
| [ ] | `log` | 9 |
| [ ] | `logdata` | 21 |
| [ ] | `maturity` | 0 |
| [ ] | `msg` | 25 |
| [ ] | `multiMatch` | 3 |
| [ ] | `noauditlog` | 3 |
| [ ] | `nolog` | 27 |
| [ ] | `pass` | 27 |
| [ ] | `pause` | 0 |
| [ ] | `phase` | 27 |
| [ ] | `prepend` | 0 |
| [ ] | `proxy` | 5 |
| [ ] | `redirect` | 2 |
| [ ] | `rev` | 1 |
| [ ] | `sanitiseArg` | 0 |
| [ ] | `sanitiseMatched` | 0 |
| [ ] | `sanitiseMatchedBytes` | 0 |
| [ ] | `sanitiseRequestHeader` | 0 |
| [ ] | `sanitiseResponseHeader` | 0 |
| [ ] | `setenv` | 1 |
| [ ] | `setrsc` | 0 |
| [ ] | `setsid` | 0 |
| [ ] | `setuid` | 0 |
| [ ] | `setvar` | 26 |
| [ ] | `severity` | 24 |
| [ ] | `skip` | 3 |
| [ ] | `skipAfter` | 24 |
| [ ] | `status` | 5 |
| [ ] | `tag` | 27 |
| [ ] | `ver` | 28 |
| [ ] | `xmlns` | 0 |

## Compatibility traps and parameter families

- [ ] The grammar explicitly rejects unsupported directives/values. In `seclang-parser.yy` the `SecConnEngine`, `SecContentInjection`, `SecHashEngine`, `SecInterceptOnError`, `SecRuleInheritance` and `SecDisableBackendCompression` productions reject `On` but accept `Off`. Test both; do not implement these as universally accepted no-ops.
- [ ] The same grammar reports unsupported `SecServerSignature`, `SecCacheTransformations`, `SecChrootDir`, `SecHashKey`, `SecHashParam`, `SecHashMethodRx`, `SecHashMethodPm`, `SecGsbLookupDb`, `SecGuardianLog`, `SecConnReadStateLimit`, `SecConnWriteStateLimit`, `SecSensorId`, `SecRulePerfTime`, `SecStreamInBodyInspection` and `SecStreamOutBodyInspection`. Reproduce the actual rejection conditions, not merely scanner recognition. Other rows are not thereby certified supported.
- [ ] Exercise `allow`, `allow:phase`, `allow:request`; phase numeric and symbolic forms; severity numeric and named forms; `ctl:requestBodyProcessor=JSON`, `XML`, `URLENCODED`; all other `ctl:` value/update forms; setvar assignment/increment/decrement/deletion; collection initialization, expiry and deprecation. These parameter families are not separate inventory rows.
- [ ] Exercise both spellings of path normalization, `@ipMatchF`/`@ipMatchFromFile`, `@pmf`/`@pmFromFile`, and multipart semicolon variable spellings. Preserve reference case/alias behavior rather than inventing new aliases.
- [ ] Test request/response body access, processors, size/depth/argument/file limits, partial-processing versus reject behavior, detection-only mode and processor errors, including multipart upload metadata and temporary-file lifecycle.

## Integrations and environmental surface

“Optional” means build/configuration dependent in the reference, **not excluded from final scope**. For each row test present/absent/error configurations where supported, and record concrete versions, build flags, runtime configuration and fixtures. This table does not assert which components the installed build enables.

| Pending | Integration/source | Required observable coverage |
| --- | --- | --- |
| [ ] | PCRE2 / legacy PCRE (`build/pcre2.m4`, `pcre.m4`) | Regex dialect, flags, captures, global matches, compile errors and limits; pin the actual reference backend. |
| [ ] | libinjection (`others/libinjection`, operators) | SQLi/XSS detection and capture/fingerprint effects. |
| [ ] | YAJL (`build/yajl.m4`, JSON processor) | JSON arguments, nesting/depth, malformed input and processor errors. |
| [ ] | libxml2 (`build/libxml.m4`, XML processor) | XPath variables, namespaces, DTD/schema validation, external-entity policy and error paths; local fixtures only. |
| [ ] | GeoIP / MaxMind (`build/libgeoip.m4`, `libmaxmind.m4`) | Database selection/load failure, geoLookup and GEO values; local synthetic databases. |
| [ ] | LMDB / memory collections (`build/lmdb.m4`, `src/collection`) | GLOBAL/IP/SESSION/USER/RESOURCE keys, persistence, expiry, deletion, concurrent access and cross-transaction visibility. |
| [ ] | ssdeep (`build/ssdeep.m4`) | fuzzyHash parameters, file errors and threshold results. |
| [ ] | Lua (`build/lua.m4`, `src/rule_script.cc`, inspectFile) | SecRuleScript/inspectFile loading, invocation, return values, errors and resource lifetime. |
| [ ] | libcurl / TLS (`build/curl.m4`, `src/utils/https_client.*`) | SecRemoteRules, key handling, failures and fail action; isolated local endpoints, never external targets. |
| [ ] | File/network/host services (`src/operators`, actions, transaction) | pm/ipMatch files, inspectFile/exec, RBL/DNS, environment/identity/time variables and host-provided request metadata; deterministic isolated fixtures. |
| [ ] | Audit/debug logging (`src/audit_log`, `src/debug_log`) | Serial/concurrent, native/JSON, parts, relevant status, file permissions, write failures and transaction/rule associations. |
| [ ] | Unicode and upload resources (`SecUnicodeMapFile`, body processors) | Code-page mappings, decoding failures, temporary paths, permissions, retention and cleanup. |

## Architecture handoff and evidence boundaries

The inventory specifies observable obligations, not a C/C++ API/ABI or internal representation. Architecture owns crate/API boundaries and generator selection; compatibility work supplies row-level fixtures and reference outcomes. The core remains synchronous and independently usable; immutable rules and Engine are Send + Sync, transactions are Send and may retain non-static byte borrows. Public extension points cover Operator, Transformation, Action, Variable and Observer. Production must not depend on libmodsecurity or verification tools. New/changed unsafe boundaries require independent per-object verification; this documentation introduces none.

Architecture coordination confirmed this recognition-versus-runtime distinction and requested no inventory correction. See the [architecture contracts](https://github.com/ADD-SP/modsec/blob/d585453dad5b5c0f3782c7b83d046cbcb29e72b9/docs/design/architecture.en.md) (PR #26; intended local path `../design/architecture.en.md`) for ownership and module boundaries. Logos plus external-token LALRPOP remains a provisional generator choice pending implementation spikes, not a compatibility support claim. Optional integrations remain in final scope.

No dependencies or Cargo.lock are added here. Future dependency additions/upgrades must check **every newly locked direct/transitive/build/dev crate version** against its publication timestamp: strictly more than 336 hours old at introduction, with evidence recorded in the PR; also run cargo audit/deny. Optional native integrations need versions, build instructions, thread-safety and lifecycle contracts.

Inventory extraction: scanner definition lines before the lexer rules are grouped by `CONFIG_`/`CONGIG_`/`DIRECTIVE`, `VARIABLE_`/`RUN_TIME_VAR_`, `OPERATOR_`, `ACTION_TRANSFORMATION_`, and remaining `ACTION_` (excluding severity values). Deduplicate public spellings, retaining aliases; group action parameter values under their action name. Counts: **83 directives, 109 variables, 39 operator spellings, 38 transformation spellings, 56 actions/ctl names**. For each spelling count distinct selected CRS files matching `(?<![A-Za-z0-9_])` + escaped spelling + `(?![A-Za-z0-9_])`, case-insensitively. No tests/regression files or plugin trees are included in this prioritization scan; they remain within milestone validation as applicable.

Local provenance checks: `pkg-config --modversion modsecurity` returned `3.0.17`; release archive SHA-256 is `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`; scanner SHA-256 is `1ac56a2218c3bb93d6cd1a9d051a8eebd77149cf00132753c04ebad54f601f4e`. This source-only inventory does not replace runtime version/component verification, official suite execution or differential testing.

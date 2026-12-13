# 兼容性实现检查清单

[English](compatibility.en.md)

## 权威依据与解释

目标：未经修改的 ModSecurity **v3.0.17**；首个集成里程碑：OWASP CRS **v4.31.0**，提交 `af4996c059bb1bdfc269f685b5c816d33027f242`。参考实现实际行为优先于文档。本清单用于规划，**不代表已支持**。所有未勾选项均待实现及独立证据，包括 CRS 未使用的项目以及参考实现拒绝的语法。

来源定位：[扫描器](https://github.com/owasp-modsecurity/ModSecurity/blob/v3.0.17/src/parser/seclang-scanner.ll)、[文法](https://github.com/owasp-modsecurity/ModSecurity/blob/v3.0.17/src/parser/seclang-parser.yy)，以及官方发布包中的 `src/{variables,operators,actions}`、`src/actions/transformations`、`src/transaction.cc`、`src/request_body_processor`、`configure.ac` 和 `build/*.m4`。扫描器清单包含兼容性及未支持的拼写；确定语义前必须检查文法产生式和执行代码。在线参考手册仅供解释，不是固定版本的验收判据。

CRS 列：仅统计 `rules/*.conf` 和 `crs-setup.conf.example` 中不区分大小写、按标识符边界匹配的**文本出现**文件数，包含注释。这是保守的优先级提示，**不是解析后的使用情况或执行覆盖率**；零不代表范围外。别名单列。转换函数带 `t:`，操作符带 `@`，`ctl:` 子动作单列。所有项目初始均待完成。

## 完成约定

- [ ] 每行勾选前记录实现负责人、测试、参考构建与配置、被测 SHA、证据及未解决差异。
- [ ] 对齐完整规则加载的接受或拒绝、错误类别和有效配置；测试合法与非法值、引号、大小写、转义、续行、注释、包含文件、相对路径、默认值、更新及重复 ID。
- [ ] 比较各阶段结果与错误、提前终止、匹配与捕获、后续规则可读值、动作顺序、干预参数、日志和跨事务持久化；仅 HTTP 状态相同不够。
- [ ] 覆盖变量选择器、集合键与正则、排除、计数、宏展开、缺失/空/二进制值、否定和隐式正则操作符、转换顺序/重置/缓存/multiMatch 及规则链/跳过/标记。
- [ ] 保留官方和 CRS 测试的原始输入与预期；区分测试通过与行为兼容，单列参考行为偏离预期及适配器故障。
- [ ] 仅使用隔离的本地夹具和合成流量；保留原始观测、规范化规则和缩减后的历史反例。不比较内部 token/AST 的一致性。

## 枚举范围

### 指令 (83)

| 待完成 | 名称 | CRS 文件数 |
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

### 变量 (109)

| 待完成 | 名称 | CRS 文件数 |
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

### 操作符 (39)

| 待完成 | 名称 | CRS 文件数 |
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

### 转换函数 (38)

| 待完成 | 名称 | CRS 文件数 |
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

### 动作 (56)

| 待完成 | 名称 | CRS 文件数 |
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

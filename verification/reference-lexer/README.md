# Reference lexer batch transport

This isolated adapter transports synthetic source strings to an observer built from a separate, unmodified checkout copy of ModSecurity v3.0.17 plus a reviewed observation-only scanner patch. It stores the exact input record, observer stdout/stderr bytes, and exit status for each case. It does not classify, normalize, compare, shrink, or make compatibility verdicts. The observer protocol is one source on stdin and raw token/diagnostic observation on stdout; semantic category, matched bytes, byte spans, and lexical diagnostics belong to that observer implementation.

```sh
python3 verification/reference-lexer/adapter.py --observer /path/to/reference-lexer-observer \
  --cases fixtures.jsonl --evidence evidence/run-001
```

Each JSONL record has a string `source`; use local synthetic fixtures only. The evidence path must be empty (or new); reuse is rejected to prevent stale artifacts. Nonzero observer exits are retained and the batch continues through later valid cases, then returns a nonzero aggregate status. Malformed input stops processing immediately. Keep the evidence directory with the exact reference source revision, observer patch, build flags/dependencies, environment, and command. Compare instrumented and pristine reference behavior separately under §5.1 before relying on observations. This transport does not implement that transparency check and is not suitable as a formal oracle until the observer and checks have independent review. It never invokes or links the Rust engine.

## 离线参考 Lexer 批处理传输

此隔离适配器将合成源文本发送到由 ModSecurity v3.0.17 独立源码副本及仅观测插桩补丁构建的观察器。它逐例保存原始输入记录、观察器标准输出/错误字节及退出状态。它不分类、规范化、比较、缩减或作出兼容性结论。观察器协议为标准输入接收一份源文本、标准输出给出原始词法记录；语义类别、匹配字节、字节跨度和词法诊断由观察器实现负责。

```sh
python3 verification/reference-lexer/adapter.py --observer /path/to/reference-lexer-observer \
  --cases fixtures.jsonl --evidence evidence/run-001
```

每条 JSONL 记录包含字符串字段 `source`；仅使用本地合成夹具。证据路径必须为空（或为新建路径）；拒绝复用以避免遗留记录。观察器非零退出会被保存，批处理仍继续执行后续有效用例，最后返回非零汇总状态。输入格式错误则立即停止。证据目录应连同参考源码版本、插桩补丁、构建参数/依赖、环境及命令一并保存。依照 §5.1，须另行对照插桩版与未插桩版，确认透明性后才能依赖观测结果。本传输本身不实现透明性验证，且在观察器及检查通过独立审查前不得用于正式判定。它不会调用或链接 Rust 引擎。

## Process-level parity helper (experimental)

`parity.py` runs pristine and instrumented commands on the same JSONL source and stores both raw stdout/stderr/status plus a `parity.json` summary. Example:

```sh
python3 verification/reference-lexer/parity.py --cases fixtures.jsonl \
  --evidence evidence/parity-001 --pristine /path/to/pristine-cli \
  --instrumented /path/to/instrumented-cli
```

This is only process-stream parity. It does not compare parser-visible state or prove instrumentation is non-interfering; identical output is necessary but insufficient evidence. No observer patch/build or qualified official comparison is currently included, so the tool must not be used to make formal compatibility claims. The observer token/span/diagnostic protocol is also not yet implemented; the existing adapter only transports bytes.

## 进程级 parity 辅助工具（实验性）

`parity.py` 使用相同 JSONL 源文本运行未插桩与插桩命令，并保存双方原始 stdout/stderr/状态以及 `parity.json` 汇总。例如：

```sh
python3 verification/reference-lexer/parity.py --cases fixtures.jsonl \
  --evidence evidence/parity-001 --pristine /path/to/pristine-cli \
  --instrumented /path/to/instrumented-cli
```

这仅比较进程输出流，不能比较解析器可见状态，也不能证明插桩没有干扰；输出相同只是必要而非充分证据。目前尚未提供观察器补丁/构建或合格的官方实现对照，因此不得使用该工具作正式兼容性结论。Token/跨度/诊断观察协议也尚未实现；现有适配器仅传输字节。

## Pinned source copies

Prepare two isolated source trees from the Appendix A release archive with `prepare_reference.py`. It verifies the published SHA-256 before extracting both copies and writes an explicit manifest. The `instrumented` copy remains pristine until a reviewed observer patch is applied; do not interpret it as instrumented merely because of its directory name.

```sh
python3 verification/reference-lexer/prepare_reference.py \
  --archive /opt/modsecurity-v3.0.17.tar.gz --output /tmp/modsecurity-reference
```

The archive must hash to `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`.

## 固定版本源码副本

使用 `prepare_reference.py` 从附录 A 发布包准备两个隔离源码树。脚本在解压两个副本前验证已知 SHA-256，并写入明确的清单。应用经过审查的观察补丁之前，`instrumented` 副本仍是未修改源码；不能仅因目录名而将其视为已插桩。

```sh
python3 verification/reference-lexer/prepare_reference.py \
  --archive /opt/modsecurity-v3.0.17.tar.gz --output /tmp/modsecurity-reference
```

归档文件的哈希必须为 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`。

### Semantic token prototype (experimental)

On an isolated instrumentable checkout, apply the fail-closed hook to the pinned generated parser source:

```sh
python3 verification/reference-lexer/apply_parser_observer.py /path/to/isolated/src/parser/seclang-parser.cc
MODSEC_LEX_OBSERVATION_FILE=/tmp/raw-matches.jsonl \
MODSEC_LEX_TOKEN_OBSERVATION_FILE=/tmp/tokens.jsonl /path/to/observer < synthetic-rule.txt
python3 verification/reference-lexer/decode_tokens.py --source synthetic-rule.txt \
  --tokens /tmp/tokens.jsonl --matches /tmp/raw-matches.jsonl \
  --output /tmp/tokens-with-byte-spans.jsonl
```

The parser hook records the Bison token symbol and source range before lookahead movement. The decoder obtains exact byte slices from the original input, including UTF-8 multibyte content. The decoder rejects every scanner record outside the source or whose payload disagrees with source, even when unselected. A retained synthetic capture has a trailing raw range `[65,66)` for a 65-byte config and is now rejected. The scanner offset is process-global but resets in `Driver::scan_begin` for each non-empty buffer. The observation stream lacks buffer identity, so multi-input process ranges can restart without provenance; only fresh one-input processes are supported. Neither the extra byte nor reset lifecycle is resolved. Structured lexical diagnostics and §5.1 pristine/instrumented semantic transparency remain absent. This prototype is experimental and cannot support formal compatibility judgments.

The pinned instrumented source copy now builds successfully and its upstream `make check` completes with 5,123/5,123 passing; the pristine copy independently has the same aggregate result. Build/test artifacts are listed in `DESIGN.md`. This is only an aggregate smoke comparison: no per-case output equality, parser-visible state comparison, or observed token stream has been qualified, so §5.1 formal use remains blocked.

An experimental synthetic end-to-end capture is now retained: the official rules-check utility loaded a benign local rule with UTF-8 `café`, producing semantic token events and raw Flex matches. The decoder selects the scanner match ending at the parser's token end boundary; it therefore excludes leading whitespace and quote delimiters. The captured out-of-source scanner range is rejected by the decoder. Evidence IDs and the Bison start-location, trailing-scanner-offset, and process-global offset limitations are recorded in `DESIGN.md`. Flex must regenerate `seclang-scanner.cc` after applying the `.ll` patch. This smoke does not constitute §5.1 transparency evidence; diagnostic capture and per-case pristine/instrumented parity remain outstanding.

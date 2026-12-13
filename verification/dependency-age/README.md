# Cargo dependency age checker / Cargo 依赖发布时间检查器

This standalone, offline-capable Python tool checks crates.io registry package versions in a `Cargo.lock` against locally captured crates.io release publication timestamps. It has no third-party dependencies. The introduction instant is supplied explicitly in UTC; the gate requires an age **strictly greater than 336 hours**. Missing or malformed evidence fails closed. Custom registries and other sourced packages fail closed because crates.io records cannot establish their publication age.

这是一个独立、可离线运行的 Python 工具，用本地保存的 crates.io 发布记录检查 `Cargo.lock` 中的 crates.io registry 依赖版本。无第三方依赖。引入时间必须显式指定为 UTC；依赖年龄必须**严格大于 336 小时**。证据缺失或格式错误时检查失败。自定义 registry 和其他带来源的软件包会导致检查失败，因为 crates.io 记录无法证明其发布时间。

## Evidence format / 证据格式

Provide a JSON object keyed by the exact `name version` pair. `published_at` is the release source publication time in ISO-8601 UTC (`Z` suffix), not a local checkout or cache time. Capture it from the crates.io release record/API and retain the evidence file with the change for offline reproduction.

JSON 对象以精确的 `name version` 为键。`published_at` 是发布源记录中的发布时间，使用 ISO-8601 UTC（以 `Z` 结尾），不得使用本地检出或缓存时间。应从 crates.io 版本记录/API 获取，并随变更保留证据文件，以便离线复现。

```json
{
  "serde 1.0.0": {
    "source": "crates.io",
    "published_at": "2024-01-01T00:00:00Z"
  }
}
```

## Usage / 用法

```sh
python3 verification/dependency-age/check.py \
  --lock Cargo.lock \
  --evidence verification/dependency-age/releases.json \
  --introduced-at 2026-12-13T12:00:00Z
python3 verification/dependency-age/test_check.py
```

Exit status: `0` means all eligible versions pass, `1` means age/evidence failures, and `2` means invalid input, unsupported package source, or an unreadable file. Local packages without a source are excluded; only the canonical crates.io registry is supported, with packages checked by exact locked name and version. Cargo.lock must be valid TOML with package entries.

退出码：`0` 表示所有受支持的依赖通过，`1` 表示年龄或证据检查失败，`2` 表示输入无效、软件包来源不受支持或文件不可读。无 source 的本地 package 不纳入检查；仅支持规范 crates.io registry，并按 lock 中精确的名称和版本核验。Cargo.lock 必须是有效 TOML 且包含 package 条目。

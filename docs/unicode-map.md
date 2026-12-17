# Unicode mapping files

`SecUnicodeMapFile` loads an immutable map while compiling a file-backed ruleset:

```apache
SecUnicodeMapFile unicode.mapping 20127
```

The first argument is a local mapping file and the second is its decimal code
page. Relative paths are resolved against the directory of the configuration
file containing the directive (including included files); absolute paths are
used as supplied. Missing files, malformed entries, and absent code-page
sections fail loading. The active map belongs to that ruleset, so independently
loaded rulesets may safely use different maps concurrently. It applies to
`t:urlDecodeUni`, including `multiMatch` rounds. Standalone transformation APIs
without an explicit map use ModSecurity's default byte semantics for `%uHHHH`:
the low byte is emitted, except U+FF01..U+FF5E which map to ASCII `!`..`~`.
An explicit map takes precedence when it contains the scalar. Missing entries
use the same low-byte/fullwidth fallback; they do not retain the `%uHHHH` text.
For example, with `1252\n1242:51 ff34:5a\n`, `%u1242+%uFF34+%u2363`
converts to `Q Z c`. Without a map the same input converts to `B T c`.
See [ordinary fallback evidence](../verification/gaps/TRANSFORM-MAP-FALLBACK-001.md)
for the measured scope and limitations.

`RuleSet::unicode_map_code_page()` returns `Some(page)` for the selected map and
`None` when the directive was absent. It reports only the effective decimal
code page from stored metadata; it never reveals the path or table. For example,
a harmless map section `20127` with `0041:41` selects ASCII page 20127.

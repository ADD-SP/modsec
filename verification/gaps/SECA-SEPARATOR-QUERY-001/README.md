# SECA-SEPARATOR-QUERY-001 — quoted separator query effect

- Category: semantic compatibility regression; status: fixed in PR #450 follow-through.
- Scope: v3.0.17 `SecArgumentSeparator` quoted/unquoted setting and automatic URI-query argument splitting.
- Discovery SHA: `7aac34d8db8e1791e6f027e39cbd053b670e6c23` (review request #6347789071).
- Synthetic only: query fields use `fruit=pear` and `fruit=apple` / `fruit=banana`; no network traffic or security payloads.

## Reproduction

Native source: `native.cpp`; compile with `g++ native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/seca-query`, then run `/tmp/seca-query`. Environment: installed `libmodsecurity` 3.0.17 (`pkg-config --modversion modsecurity`). Raw output is `native.out`.

Rust reproduction: `cargo test -p modsec --test request_fields quoted_separator_retains_native_query_field_split_and_marker_controls --locked`. The test uses the same `:` delimiter, `fruit` query labels, `ARGS_GET:fruit` selector, `@streq apple` marker, rule ID 789001 and status 451. It tests unquoted, single-quoted, and double-quoted settings. `fruit=pear:fruit=apple` denies with status 451; `fruit=pear:fruit=banana` continues; `fruit=pear&fruit=apple` continues because `&` is not the configured separator. This is a genuine observable query-argument split, not a pre-parsed argument.

Native v3.0.17 gives the same positive and negative outcomes for each of `:`, `':'`, and `":"`. Empty `''` and multi-character `'::'` fail loading. Trailing text `':' trailing` loads but does not change the effective separator (the `&` control URI triggers the marker while colon-separated URI does not). Rust now retains the default/prior separator in this trailing-text case. Existing typed error checks remain for empty and multi-character values.

The native output is preserved verbatim in `native.out`; source and commands are retained here. Tests directly inspect public transaction outcomes and are regression coverage. This finding concerns only the documented finite cases, not general compatibility proof.

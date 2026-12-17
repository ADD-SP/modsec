# REQUEST-HEADERS-NAMES-KEYED-001: literal selectors on header-name collections

- Category: functional capability / compatibility evidence
- Status: implementation and targeted independent oracle comparison complete; reviewer follow-up pending.
- Scope: literal `REQUEST_HEADERS_NAMES` and `RESPONSE_HEADERS_NAMES` selectors, counts, and phase availability on benign synthetic headers only.
- Discovery SHA: `b20ed12af7b715425256362eaef1d4cfca7cbc61`.
- Reference: unmodified ModSecurity v3.0.17, local public C API (`pkg-config --modversion modsecurity` => `3.0.17`), compiled with `gcc /tmp/oracle.c -o /tmp/oracle $(pkg-config --cflags --libs modsecurity)`; only synthetic X-Fruit/X-Other headers and benign values used.
- Input rules: `REQUEST_HEADERS_NAMES:X-FRUIT` with `@streq X-Fruit`, `&REQUEST_HEADERS_NAMES:x-fruit` with `@eq 2`, and `RESPONSE_HEADERS_NAMES:X-Fruit` with `@streq X-Fruit`. Request supplied `X-Fruit: plum`, `x-fruit: pear`, `X-Other: X-Fruit`; response supplied `X-Fruit: pear`.
- Reference observations: all rules loaded (`load=3`). The request selector fired with status 451; its public intervention log identifies `REQUEST_HEADERS_NAMES:X-Fruit`, value `X-Fruit`. The response selector fired at phase 3 with status 453 and identifies `RESPONSE_HEADERS_NAMES:X-Fruit`, value `X-Fruit`. Isolated count rule (`&REQUEST_HEADERS_NAMES:x-fruit @eq 2`) loaded (`load=1`) and fired with status 452, reported value `2`.
- Rust regression: `cargo test --locked -p modsec --test header_name_selectors` exercises those hits, distinguishes values from names, duplicate count, case variant, absent selector, regex selector (no scope claim), response miss/absence, phase order, and transaction isolation.
- Reproduction: run the C probe against local installed v3.0.17 as above; count probe used same compile flags and a separate temporary source. Rust command as given above.
- Limits: does not establish general selector case-folding beyond the tested request spelling, wildcard/regex/exclusion behavior, macro identity, or other variable families. No external traffic or real header data.

## T-2564 duplicate spelling follow-through (open)

Public #1154 comment 7820706153 is independently reproduced by new author clients
on integrated edc150fff08b023144f65b0ad53e58c794a5eb8b. Immediate literal-NAMES
logdata agrees but subsequent TX.saved spelling differs with X-Herb / x-herb.
Root cause is duplicate effect replay order, not lookup/byte folding.
2aa48cbe6ad04f56cee5022174ce161a39097575 reverses ordinary literal NAMES effects
as paired contexts for both request and response. Evidence, original actual
BEFORE results, minimized scope and permanent assertions are in
verification/header-garden/README.md. Author AFTER 108 paired transactions
(12 configs) agrees; independent exact-head and integrated verification remain
open. Existing original evidence is retained; no new duplicate gap ID created.

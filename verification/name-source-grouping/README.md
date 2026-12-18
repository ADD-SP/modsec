# Complete-source argument-name group ordering

This offline fixture set preserves exact ordinary rules and native v3.0.17
public API observations from T2764, freshly rerun during T2770. `cases.tsv` has
case ID, rule basename, URI and body, separated by tabs (including empty body).
`native.out` concatenates raw native stdout with `CASE` markers. Each case loads
once and executes the specified request followed by an empty reset transaction,
with all five phases. The Rust permanent test compares ordered retained messages
and successful phase outcomes to these snapshots. No native internal ordering
or implementation detail is asserted independently of observable effects.

Run the permanent regression:

```
cargo test -p modsec --test ordinary_macro_setvars name_source_grouping --locked
```

To regenerate native observations using the local unmodified installation:

```
c++ -std=c++17 verification/name-source-grouping/native.cpp \
  $(pkg-config --cflags --libs modsecurity) -o /tmp/name-source-native
python3 verification/name-source-grouping/replay.py /tmp/name-source-native \
  > /tmp/name-source-native.out 2> /tmp/name-source-native.stderr
cmp verification/name-source-grouping/native.out /tmp/name-source-native.out
```

The replay client takes only local fixture paths and inert URI/body strings.
Native output records load, phase return/intervention and complete retained
rule ID/message/logdata snapshots. Messages are hex-encoded losslessly. The Rust
test maps `Outcome::Continue` to native success/no-intervention; native default
status 200 is not an additional Rust intervention. No events are sorted or
coalesced. Original stderr callback output is archived in task evidence; callback
formatting and nondeterministic native IDs are not snapshot assertions.

Controls cover all three name families, bare/literal/slash, query/form/mixed,
phases 1–3 matching, all five phase snapshots, capture, t:none/t:lowercase,
unconditionalMatch, renaming, original T2371 forward/mirror/distinct/negative,
and independent empty transactions. Full campaigns and excluded scopes are held
as listed in `../gaps/T2770-NAME-SOURCE-GROUP-001.md`. This is not a general parity
claim or independent repair acceptance.

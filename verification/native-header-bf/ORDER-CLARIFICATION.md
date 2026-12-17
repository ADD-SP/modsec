# Source-derived clarification for the participating author

This is clarification of existing BEFORE observations, not new executions and not independent verification. `before-comparison.json` is at archive root, not under `src/`.

## Installed source ordering

The lowercase sum includes the complete `X-` prefix. At initial 11 buckets: X-Pear=589/6, X-Plum=611/6, X-Fig=475/2, X-Lime=588/5, X-Date=579/7, X-Quince=810/7 (sum/bucket). Buckets are NOT traversed in numeric order.

`AnchoredSetVariable` reserves10, uses emplace on unordered_multimap, and resolve pushes each iterated node to the beginning of its result. In installed GCC14, `hashtable.h:841` inserts a new distinct key at its bucket head; if bucket was empty, its group goes at global list head. Consequently reverse resolve preserves first-seen bucket-group order until rehash, groups later collisions into the earlier bucket position, and reverses each group's internal insertion direction. E.g. for Pear/Fig/Plum, the global forward list after the first two is Fig/Pear; inserting Plum before Pear yields Fig/Plum/Pear -> reverse Pear/Plum/Fig. Lime/Date/Quince -> global Quince/Date/Lime -> reverse Lime/Date/Quince: the collision was already adjacent, so unchanged order is expected.

Equivalent names are inserted immediately before the first equivalent for this hash/path. Source nuance: `_M_insert_multi_node` can insert after an equivalent hint, but ordinary emplace supplies end/null hint. `_M_compute_hash_code` only finds a hint by full-table scan at small sizes; `functional_hash.h:295` defaults __is_fast_hash<MyHash> to true, so `hashtable_policy.h:303` sets that threshold to zero. Thus nonempty MyHash tables use null hint, `_M_find_before_node`, before-first insertion. Case-insensitive equality groups case variants; each VariableValue preserves spelling and value.

At the twelfth header, load factor1 and prime rehash policy change11 to23 buckets before inserting that header. Multi-key `_M_rehash(...,false_type)` at hashtable.h:2660 onward traverses the old forward list. If the next node has the same NEW bucket as the preceding node, insert after that preceding node (preserve the contiguous run, even for unequal keys). Otherwise insert at new bucket head, or global head if this new bucket is empty. Then insert the triggering new header using usual rules and reverse resolve. A stable grouping-only algorithm cannot represent this rehash behavior.

These statements derive from unchanged source plus already measured fixed cases. They do not establish arbitrary platform behavior, arbitrary input coverage, or additional 3+-equivalent observations.

## Twelve actual observations (ABFZ projection)

Raw records and all four section-selection variants remain in `before-comparison.json` and `raw/`. Below retains header spelling, values and order; request/response starts are omitted only in this explanatory table.

### absent_response
Whole Serial comparison: typed-restriction.
- Native B: X-Quince: golden | X-Quince: ripe | X-Lime: green
- Rust BEFORE B: typed MissingSectionFacts(F); no serialization
- Native F: 
- Rust BEFORE F: typed MissingSectionFacts(F); no serialization

### adjacent
Whole Serial comparison: equal.
- Native B: X-Quince: golden | X-Quince: ripe | X-Lime: green
- Rust BEFORE B: X-Quince: golden | X-Quince: ripe | X-Lime: green
- Native F: X-Plum: purple | X-Plum: round | X-Fig: sweet | X-Fig: fresh | X-Date: soft
- Rust BEFORE F: X-Plum: purple | X-Plum: round | X-Fig: sweet | X-Fig: fresh | X-Date: soft

### bucket_collision
Whole Serial comparison: different.
- Native B: X-Pear: golden | X-Plum: purple | X-Fig: sweet
- Rust BEFORE B: X-Pear: golden | X-Fig: sweet | X-Plum: purple
- Native F: X-Lime: green | X-Date: soft | X-Quince: ripe
- Rust BEFORE F: X-Lime: green | X-Date: soft | X-Quince: ripe

### case_changed
Whole Serial comparison: different.
- Native B: X-Quince: golden | x-quince: ripe | X-Lime: green
- Rust BEFORE B: X-Quince: golden | X-Lime: green | x-quince: ripe
- Native F: X-Plum: purple | x-plum: round | X-Fig: sweet | x-fig: fresh | X-Date: soft
- Rust BEFORE F: X-Plum: purple | X-Fig: sweet | x-plum: round | X-Date: soft | x-fig: fresh

### collision
Whole Serial comparison: different.
- Native B: X-Pear: golden | X-Pear: ripe | X-Plum: purple | X-Lime: green
- Rust BEFORE B: X-Pear: golden | X-Plum: purple | X-Pear: ripe | X-Lime: green
- Native F: X-Pear: soft | X-Pear: fresh | X-Plum: round | X-Fig: sweet
- Rust BEFORE F: X-Pear: soft | X-Plum: round | X-Pear: fresh | X-Fig: sweet

### empty
Whole Serial comparison: equal.
- Native B: 
- Rust BEFORE B: 
- Native F: 
- Rust BEFORE F: 

### negative
Whole Serial comparison: different.
- Native B: X-Quince: golden | X-Quince: ripe | X-Lime: green
- Rust BEFORE B: X-Quince: golden | X-Lime: green | X-Quince: ripe
- Native F: X-Plum: purple | X-Plum: round | X-Fig: sweet
- Rust BEFORE F: X-Plum: purple | X-Fig: sweet | X-Plum: round

### no_repeat
Whole Serial comparison: different.
- Native B: X-Quince: golden | X-Lime: green | X-Pear: ripe
- Rust BEFORE B: X-Quince: golden | X-Lime: green | X-Pear: ripe
- Native F: X-Plum: purple | X-Apricot: round | X-Pear: fresh | X-Fig: sweet | X-Date: soft
- Rust BEFORE F: X-Plum: purple | X-Fig: sweet | X-Apricot: round | X-Date: soft | X-Pear: fresh

### one
Whole Serial comparison: equal.
- Native B: X-Quince: golden
- Rust BEFORE B: X-Quince: golden
- Native F: X-Plum: purple
- Rust BEFORE F: X-Plum: purple

### public_minimal
Whole Serial comparison: different.
- Native B: X-Quince: golden | X-Quince: ripe | X-Lime: green
- Rust BEFORE B: X-Quince: golden | X-Lime: green | X-Quince: ripe
- Native F: X-Plum: purple | X-Plum: round | X-Fig: sweet | X-Fig: fresh | X-Date: soft
- Rust BEFORE F: X-Plum: purple | X-Fig: sweet | X-Plum: round | X-Date: soft | X-Fig: fresh

### renamed_subset
Whole Serial comparison: different.
- Native B: X-Pear: golden | X-Pear: ripe | X-Lime: green
- Rust BEFORE B: X-Pear: golden | X-Lime: green | X-Pear: ripe
- Native F: X-Apricot: purple | X-Apricot: round | X-Fig: sweet | X-Fig: fresh | X-Date: soft
- Rust BEFORE F: X-Apricot: purple | X-Fig: sweet | X-Apricot: round | X-Date: soft | X-Fig: fresh

### twelve_distinct
Whole Serial comparison: different.
- Native B: X-Melon: fruit10 | X-Pear: fruit1 | X-Lime: fruit5 | X-Cherry: fruit8 | X-Plum: fruit2 | X-Quince: fruit6 | X-Mango: fruit9 | X-Apple: fruit0 | X-Date: fruit4 | X-Apricot: fruit7 | X-Fig: fruit3 | X-Peach: fruit11
- Rust BEFORE B: X-Apple: fruit0 | X-Pear: fruit1 | X-Plum: fruit2 | X-Fig: fruit3 | X-Date: fruit4 | X-Lime: fruit5 | X-Quince: fruit6 | X-Apricot: fruit7 | X-Cherry: fruit8 | X-Mango: fruit9 | X-Melon: fruit10 | X-Peach: fruit11
- Native F: X-Lime: ripe6 | X-Plum: ripe9 | X-Cherry: ripe3 | X-Pear: ripe10 | X-Melon: ripe1 | X-Apricot: ripe4 | X-Fig: ripe8 | X-Mango: ripe2 | X-Quince: ripe5 | X-Apple: ripe11 | X-Date: ripe7 | X-Peach: ripe0
- Rust BEFORE F: X-Peach: ripe0 | X-Melon: ripe1 | X-Mango: ripe2 | X-Cherry: ripe3 | X-Apricot: ripe4 | X-Quince: ripe5 | X-Lime: ripe6 | X-Date: ripe7 | X-Fig: ripe8 | X-Plum: ripe9 | X-Pear: ripe10 | X-Apple: ripe11

## Continuity limitation

Disposable /tmp paths disappeared at turn boundaries. The BEFORE source-only archive was restored to the same path; all61 manifest entries verify byte-identical. Physical inode continuity across turns cannot be claimed. Both clients read the same physical input paths during original BEFORE execution. An AFTER run must disclose restoration and must use these exact restored files, not regenerated/similar files. No measurements were rerun just to package this clarification.

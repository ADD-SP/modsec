# Counts of current-rule members

Ordinary non-chain rules support `&RULE:msg`, `&RULE:rev`, and `&RULE:severity` as count targets. The count is cardinality: a present message counts as one; an absent message counts as zero. Revision and severity may be absent while their counts are zero. Numeric operators use the ordinary decimal count behavior.

This support is limited to the exact selectors above on ordinary rules. Chain ownership, dynamic metadata, logdata, bare collection forms, and other member selectors are unsupported and are not implied by this feature. See `verification/gaps/COUNT-RULE-MEMBER-001.md` for a native v3.0.17 reproduction and measured outcomes.

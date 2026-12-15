# Counts of current-rule members

Ordinary non-chain rules support `&RULE:msg`, `&RULE:rev`, `&RULE:severity`, and `&RULE:logdata` as count targets. The count is member presence (zero or one), not the length of the text: present literal and dynamically expanded `logdata` count as one; an absent member counts as zero. Numeric operators use the ordinary decimal count path.

This support is limited to these exact selectors on ordinary rules. It does not imply chain ownership or other member selectors. See `verification/gaps/COUNT-RULE-MEMBER-001.md` and `verification/gaps/COUNT-RULE-LOGDATA-001.md` for scope and evidence. The T-1171 gap record includes the raw native v3.0.17 public-API bundle and reproduction steps.

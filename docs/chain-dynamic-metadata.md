# Dynamic metadata on completed rule chains

A completed chain retains one ordinary message owned by the starter rule ID. For the ordinary `msg` and `logdata` fields independently, the starter's explicit value wins; otherwise the nearest continuation that declares that field supplies it. Dynamic macros in the selected value are expanded when the chain completes, after actions from successful members have run. Tags from continuations are retained before starter tags, in member and declaration order; duplicates are preserved. A continuation miss does not retain the chain message, although effects of already-matched members remain.

This deliberately narrow compatibility slice does not promise dynamic handling for other metadata, nested macros, other contexts, or body-derived values. Example:

```apache
SecRule REQUEST_METHOD "@streq GET" "id:8810,phase:1,pass,chain,msg:'start-%{TX.fruit}'"
SecRule TX:fruit "@streq apple" "setvar:tx.fruit=pear,msg:'child-%{TX.fruit}',tag:'child-%{TX.fruit}'"
```

The retained message has starter identity 8810 and `start-pear`; the child tag is `child-pear`.

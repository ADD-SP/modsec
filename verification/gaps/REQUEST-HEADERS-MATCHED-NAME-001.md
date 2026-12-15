# REQUEST-HEADERS-MATCHED-NAME-001: ordinary header match name omits field identity

- Category: semantic difference
- Status: open; implementation and independent re-verification pending.
- Scope: ordinary built-in `REQUEST_HEADERS` collection matching only. This record does not assert behavior for other collections.
- Discovery SHA: `426f1a09fac362de252d62f3af38ec48277f9de5`
- Input (two independent rules; benign synthetic header values):

```apache
SecRuleEngine On
SecRule REQUEST_HEADERS "@streq orchard" "id:771,phase:1,pass,nolog,setvar:TX.seen=%{MATCHED_VAR_NAME}"
SecRule TX:seen "@streq REQUEST_HEADERS:Fruit" "id:772,phase:1,deny,status:451"
```

- Transaction sequence: fresh `GET /control` with `Fruit: orchard`; fresh identical request with `Fruit: other`; fresh orchard request again.
- Unmodified reference: ModSecurity v3.0.17 (`pkg-config` version 3.0.17; source archive SHA-256 `f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50`), public C++ API, local synthetic transaction only. `g++ -std=c++17 /tmp/control.cc $(pkg-config --cflags --libs modsecurity) -o /tmp/control && /tmp/control`; rules load (`load=2`). Actual outcomes: orchard intervention/status 451; other no intervention; orchard intervention/status 451.
- Rust at the same discovery revision, `cargo run --locked -p modsec --example control302`: orchard `Continue`, actual `TX.seen` bytes `[82,69,81,85,69,83,84,95,72,69,65,68,69,82,83]` (`REQUEST_HEADERS`); other `Continue`, `TX.seen=None`; orchard again `Continue` with the same selector-only bytes.
- Reproduction and raw evidence: PR #302 comment 7721460311, including C++ source artifact `b8005933-bd7b-4c3e-bac0-ff9a4cd4ffef`, Rust source artifact `cc2d707b-55a4-443e-820d-36854431350b`, and raw outputs `a29eeed3-94a8-4917-b367-fa50123732c4` / `e55d7972-c861-4767-b7f0-403b2271c8ca`.
- Required follow-up: use public v3.0.17 observations for ordinary header spelling/casing and duplicate selection where identity is disputed; preserve candidate identity through macro/setvar context; test later candidates, misses, fresh transactions, and selector-only/scalar/custom-provider behavior. No broad conclusions about other variable families.
- Limits: observation is confined to these synthetic labels, two rules, three fresh transactions and the ordinary built-in request-header selector. No external traffic, CRS claim, or general matched-name compatibility claim.

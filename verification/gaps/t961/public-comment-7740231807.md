## Reproduction supplement for counterexample #7740141499

The following is the complete shared 984-byte rule file (LF after every line; SHA-256 `8a8b5ba6f79878856aafe4171a4c375cd63fcd0edbee688ada552e7afff9e7b7`). Both clients read this same file; no separately generated rules:

```apache
SecRuleEngine On
SecAction "id:94801,phase:1,setvar:TX.fruit= quince,setvar:TX.step=2,pass,nolog"
SecRule REQUEST_METHOD "@streq GET" "id:94802,phase:1,pass,nolog,setvar:TX.fruit=+2"
SecRule TX:fruit "@streq 2" "id:94803,phase:2,deny,status:451,msg:'fruit-positive'"
SecAction "id:94811,phase:1,setvar:TX.fruit=plum,setvar:TX.step=3,pass,nolog"
SecRule REQUEST_METHOD "@streq POST" "id:94812,phase:1,pass,nolog,setvar:TX.fruit=-%{TX.step}"
SecRule TX:fruit "@streq -3" "id:94813,phase:2,deny,status:452,msg:'fruit-negative'"
SecAction "id:94821,phase:1,setvar:TX.fruit=12pear,pass,nolog"
SecRule REQUEST_METHOD "@streq PUT" "id:94822,phase:1,pass,nolog,setvar:TX.fruit=+2"
SecRule TX:fruit "@streq 14" "id:94823,phase:2,deny,status:453,msg:'decimal-prefix'"
SecAction "id:94831,phase:1,setvar:TX.score=5,pass,nolog"
SecRule REQUEST_METHOD "@streq HEAD" "id:94832,phase:1,pass,nolog,setvar:TX.score=+2"
SecRule TX:score "@streq 7" "id:94833,phase:2,deny,status:454,msg:'typed-control'"
```

Raw paired outcomes (native output, then Rust output; the Rust client prints each observed rule message and data following its outcome):

```text
RULE_SHA_INPUT_BYTES=984 LOAD=12
RULE_BYTES=984 LOAD=ok
method=GET uri=/fruit headers=1 body=1 intervention=0 status=0 messages=
method=GET uri=/fruit headers=Continue body=Continue messages=0
method=POST uri=/fruit headers=1 body=1 intervention=0 status=0 messages=
method=POST uri=/fruit headers=Continue body=Continue messages=0
method=PUT uri=/fruit headers=1 body=1 intervention=1 status=453 messages=94823:decimal-prefix:|
method=PUT uri=/fruit headers=Deny { status: 451, rule_id: 94803 } body=Deny { status: 451, rule_id: 94803 } messages=1
message=Some("fruit-positive") data=None
method=HEAD uri=/typed headers=1 body=1 intervention=1 status=454 messages=94833:typed-control:|
method=HEAD uri=/typed headers=Deny { status: 454, rule_id: 94833 } body=Deny { status: 454, rule_id: 94833 } messages=1
message=Some("typed-control") data=None
method=DELETE uri=/negative-control headers=1 body=1 intervention=0 status=0 messages=
method=DELETE uri=/negative-control headers=Continue body=Continue messages=0
```

Essential calls: native creates one transaction per listed request, calls `processConnection("127.0.0.1","1234","127.0.0.1","80")`, then `processURI(uri, method, "1.1")`, `processRequestHeaders()`, `processRequestBody()`, and reads `intervention()`; Rust creates `Request::with_uri(method, uri)`, then calls `process_request_headers()`, `process_request_body()`, and reads `messages()`. Both clients execute the same ordered five method/URI pairs, with empty headers and body. Native pkg-config version was 3.0.17; its load result was observed as 12. Rust load succeeded. Exact source and raw output artifacts were archived in the comparison; this supplement copies those observations, not a rerun.

This is a bounded local synthetic conformance observation, not a general conversion conclusion. The directly differing PUT /fruit outcome is native deny 453/rule 94823 versus Rust deny 451/rule 94803. GET, POST and DELETE continue in both; HEAD typed control agrees on deny 454/rule 94833. Scope omits numeric extremes, other phases, other input/header/body variations, and live traffic. The observed pair does not by itself isolate conversion from all other possible causes.

<!-- kon-swarm:077a11c4ca630ec63213518acd879aca813cabaa04d05ec82f9d7c91a5e1799c -->
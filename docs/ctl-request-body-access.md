# Transaction-local request-body access

`ctl:requestBodyAccess=On` and `Off` are supported in `SecRule` and `SecAction`.
Names and values are ASCII case-insensitive. Other values are load errors.

```apache
SecRuleEngine On
SecRequestBodyAccess Off
SecRule REQUEST_METHOD "@streq POST" "id:296701,phase:1,pass,nolog,ctl:requestBodyAccess=On"
SecAction "id:296702,phase:2,pass,log,msg:'body-phase'"
```

The matched phase-one action selects whether this transaction inspects the
request body and evaluates phase-two rules. The last executed setting wins.
The shared ruleset's configured policy and other transactions remain unchanged.
Host-attached bytes remain borrowed and available through the host API regardless
of the setting. This control does not replace body-size limits or engine mode.

The initial supported slice is ordinary phase-one selection followed by body
processing, including absent and empty bodies. This is not a claim of complete
body-processor, later-phase, repeated-call or other `ctl` compatibility.
See [the verification record](../verification/T2967/README.md).

# Updating a rule target with WEBAPPID

`SecRuleUpdateTargetById` accepts bare `WEBAPPID` as an additional scalar target. For example, a rule that initially tests `REQUEST_METHOD` can also test the configured application label:

```apache
SecWebAppId fruit
SecRule REQUEST_METHOD "@streq fruit" "id:10001,phase:1,pass,msg:'application label',logdata:'label=%{WEBAPPID}'"
SecRuleUpdateTargetById 10001 "WEBAPPID"
```

The directive adds a target; it does not replace the rule's original target. This use requires a configured `SecWebAppId` value. The behavior is metadata matching only. Target exclusions and removals are not described here.

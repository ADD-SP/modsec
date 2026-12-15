# Web application identifier

`SecWebAppId` configures plain metadata exposed to rules through the built-in `WEBAPPID` variable. The ruleset is immutable after loading; transactions sharing it observe the same configured value. If omitted, `WEBAPPID` resolves to the empty byte string. Repeated directives replace the effective value in source order. Values are configuration metadata only; this feature does not identify users or access external storage.

Example:

```apache
SecWebAppId fruit-orchard
SecRule WEBAPPID "@streq fruit-orchard" "id:10001,phase:1,pass"
```

The current loader rejects empty or quoted identifiers rather than silently ignoring malformed directives.

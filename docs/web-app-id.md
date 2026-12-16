# Web application identifier

`SecWebAppId` configures plain metadata exposed to rules through the built-in `WEBAPPID` variable. The ruleset is immutable after loading; transactions sharing it observe the same configured value. If omitted, `WEBAPPID` resolves to the empty byte string. Repeated directives replace the effective value in source order. Values are configuration metadata only; this feature does not identify users or access external storage.

Example:

```apache
SecWebAppId fruit-orchard
SecRule WEBAPPID "@streq fruit-orchard" "id:10001,phase:1,pass"
```

The loader rejects empty labels, unclosed double quotes, and trailing operands rather than silently ignoring malformed directives. `LoadError::web_app_id_cause()` returns a typed `WebAppIdError`; `Error::source()` exposes the same cause without parsing display text. `diagnostic_range()` reports UTF-8 byte positions in the originating physical source (including an EOF point for an unclosed quote).

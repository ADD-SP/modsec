# Unicode mapping files

`SecUnicodeMapFile` loads an immutable map while compiling a file-backed ruleset:

```apache
SecUnicodeMapFile unicode.mapping 20127
```

The first argument is a local mapping file and the second is its decimal code
page. Relative paths are resolved against the directory of the configuration
file containing the directive (including included files); absolute paths are
used as supplied. Missing files, malformed entries, and absent code-page
sections fail loading. The active map belongs to that ruleset, so independently
loaded rulesets may safely use different maps concurrently. It applies to
`t:urlDecodeUni`, including `multiMatch` rounds. Standalone transformation APIs
retain their existing default behavior when no explicit map is supplied.

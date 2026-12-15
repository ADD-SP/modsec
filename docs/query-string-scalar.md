# QUERY_STRING scalar presence

Direct `QUERY_STRING` evaluation yields one scalar byte value: the query bytes after `?`, or an initialized empty value when the request target has no query delimiter (and also for a trailing `?`). This is distinct from a missing keyed member such as `ARGS_GET:missing`, which yields no candidate. This rule-evaluation behavior does not define macro expansion or host lookup behavior. `REQUEST_URI` fields and the original request target remain unchanged.

The focused regression checks empty-string and numeric-zero-after-`t:length` predicates for both empty query forms, a benign `label=pear` query, and a missing dictionary key.

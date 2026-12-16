# `SecDefaultAction` inside a rule chain

An ordinary `SecDefaultAction` declaration between a chain starter and its child does not end the pending chain. The child remains part of the starter's group; an independent `SecAction` is not needed merely to make the following `SecRule` a chain member. This preserves matching and miss behavior: chain actions apply only when the full chain matches.

Regression coverage uses synthetic fruit labels and the exact quoted and reduced configurations from the compatibility record [`CHAIN-DEFAULT-DIRECTIVE-BOUNDARY-001`](../verification/gaps/CHAIN-DEFAULT-DIRECTIVE-BOUNDARY-001.md). This narrow behavior does not imply that every directive can occur inside a chain, and does not cover implicit logging inheritance.

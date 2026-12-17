# Terminal tag suffix byte preservation

A quoted `tag` ending in an ordinary open suffix can be followed by terminal literal text; the SecRule parser recognizes the final suffix only when it reaches EOF. LF and CRLF source framing are handled without discarding ordinary suffix bytes. A CR embedded in the ordinary suffix is retained as data. LF remains the physical record separator. This is not permission to absorb a following declaration: an actual following rule remains a separate declaration and the open-tag form is rejected where the grammar requires EOF.

The regression exercises parsing from memory and files, Include, byte retention, physical origins and diagnostics, rule order, and closed-tag/following-rule controls in the shared `rule_origin` target. See `verification/gaps/terminal-tag-literal-001.md` for exact scope and limitations. The public comparison uses finite synthetic fruit labels only; it is scoped evidence, not a claim of full ModSecurity compatibility.

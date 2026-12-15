# Included-source diagnostics

`Engine::load_file` maps a syntax parser's reliable byte offset back to the physical file that supplied the declaration. Offsets use UTF-8 bytes and identify original file contents (including CRLF and multibyte prefixes). This mapping applies to a single physical line; continued or otherwise ambiguous cross-line spans remain `None`. It does not change grammar, include expansion, or configuration behavior, and does not promise native ModSecurity column parity.

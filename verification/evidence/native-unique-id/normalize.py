import pathlib, re, json
for name in ["raw.txt", "raw-without-connection.txt", "raw-initial-no-connection.txt"]:
    p = pathlib.Path(name)
    if not p.exists():
        continue  # Optional historical initial capture is not required for reproduction.
    raw = p.read_text()
    matches = re.findall(r'^DUMP mode=omitted tx=(apple|pear) step=created id="([^"]+)"', raw, re.M)
    assert len(matches) == 2 and matches[0][1] != matches[1][1]
    mapping = {value: "<generated-" + fruit + ">" for fruit, value in matches}
    normalized = raw
    for value, label in mapping.items():
        normalized = normalized.replace(value, label)
    pathlib.Path(name.replace("raw", "normalized", 1)).write_text(normalized)
    pathlib.Path(name.replace("raw", "mapping", 1)).write_text(json.dumps(mapping, indent=2) + "\n")
print("Normalized generated IDs only, consistently and distinctly by fruit transaction.")


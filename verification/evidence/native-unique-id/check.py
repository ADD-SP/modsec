import pathlib, re
for name, connected in [("raw.txt", True), ("raw-without-connection.txt", False)]:
    blocks = {}
    mode = tx = step = None
    ids = {}
    for line in pathlib.Path(name).read_text().splitlines():
        if line.startswith("LOAD "):
            assert line == 'LOAD 5 error=""'
        elif line.startswith("RETURN "):
            assert line.endswith("=1"), line
        elif line.startswith("DUMP "):
            m = re.fullmatch(r'DUMP mode=(\w+) tx=(\w+) step=([\w-]+) id="([^"]*)" messages=(\d+)', line)
            assert m, line
            mode, tx, step, identity, count = m.groups()
            ids[mode, tx] = identity
            blocks[mode, tx, step] = []
            assert int(count) == (0 if step == "created" else 4 if "p2" in step else 2)
        elif line.startswith("MESSAGE "):
            assert "same_transaction=1 " in line
            rule = int(re.search(r" rule=(\d+)", line)[1])
            data = re.search(r' data="([^"]*)"', line)[1]
            uid = ids[mode, tx] if connected else ""
            expected = f"uid=<{uid}>;saved=<{uid}>"
            assert data == (expected if rule in (917101,917201,917202) else ""), line
            # The log string is C++ quoted, so its embedded quotes are escaped.
            tail = line.split(" retained_error_text=", 1)[1]
            assert ('[unique_id \\"' + ids[mode, tx] + '\\"]') in tail, line
            blocks[mode, tx, step].append(line)
    assert ids["omitted","apple"] and ids["omitted","pear"]
    assert ids["omitted","apple"] != ids["omitted","pear"]
    assert ids["empty","apple"] == ids["empty","pear"] == ""
    assert ids["supplied","apple"] == "apple" and ids["supplied","pear"] == "pear"
    for mode in ["omitted", "empty", "supplied"]:
        for fruit in ["apple", "pear"]:
            key = (mode, fruit)
            p1 = blocks[*key, "after-" + fruit + "-p1"]
            p2 = blocks[*key, "after-" + fruit + "-p2"]
            expected = [917101, 917102 if mode == "empty" or not connected else 917103]
            assert [int(re.search(r" rule=(\d+)", x)[1]) for x in p1] == expected
            assert [int(re.search(r" rule=(\d+)", x)[1]) for x in p2] == expected + [917201,917202]
            assert p2[:2] == p1
        assert blocks[mode,"apple","after-pear-p1-retained"] == blocks[mode,"apple","after-apple-p1"]
        assert blocks[mode,"pear","after-apple-p2-retained"] == blocks[mode,"pear","after-pear-p2"]
    print(name + ": PASS: six transactions, both phases, exact retained snapshots, supplied/empty/generated distinction and all public call return values.")


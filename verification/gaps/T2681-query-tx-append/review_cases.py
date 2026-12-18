"""Fresh bounded reviewer-requested ordinary plant/TX comparisons."""
import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parent
out = root / "review-cases"
out.mkdir(exist_ok=True)
base = (root / "base.conf").read_text()
cases = []
for key in ["0", "7leaf", "_leaf", "LeAf"]:
    for assigned in [key, key.swapcase()]:
        conf = base.replace("TX.leaf=maple", f"TX.{assigned}=maple")
        conf = conf.replace("%{TX.leaf}", f"%{{TX.{key}}}")
        conf += f"SecRuleUpdateTargetByMsg plant-label TX:{key}\n"
        cases.append((f"key-{len(cases)}", conf, "/plants?tree=birch"))
for selector in ["tree", "/^tree$/"]:
    for leaf in ["maple", "birch"]:
        for uri in ["/plants?tree=cedar&tree=maple&tree=cedar", "/plants?tree=maple&tree=cedar&tree=cedar", "/plants?tree=birch"]:
            conf = base.replace("ARGS_GET:tree", "ARGS_GET:" + selector)
            conf = conf.replace("TX.leaf=maple", f"TX.leaf={leaf}")
            # Each candidate appends its snapshot to a trace and then changes the
            # source collection, distinguishing eager snapshots from live lookup.
            conf = conf.replace("setvar:TX.hit=+1,", "setvar:TX.trace=%{TX.trace}/%{MATCHED_VAR},setvar:TX.leaf=birch,setvar:TX.hit=+1,")
            conf = conf.replace("logdata:'%{TX.leaf}|", "logdata:'%{TX.trace}|%{TX.leaf}|")
            conf += "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n" * 2
            cases.append((f"replay-{len(cases)}", conf, uri))
# Two rules with the same message get both updates; an intervening assignment
# supplies the second rule's fresh snapshot, while prior actions affect readback.
conf = base.replace("SecRule TX:hit", 'SecAction "id:268103,phase:1,pass,nolog,setvar:TX.leaf=cedar"\n'
                    + base.splitlines()[2].replace("268101", "268104") + "\nSecRule TX:hit")
conf += "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n" * 2
cases.append(("composed", conf, "/plants?tree=cedar&tree=maple&tree=cedar"))
for selector in ["tree", "/^tree$/"]:
    conf = base.replace("ARGS_GET:tree", "ARGS_GET:" + selector)
    conf = conf.replace("setvar:TX.hit=+1,", "capture,setvar:TX.leaf=%{TX.1},setvar:TX.hit=+1,")
    conf += "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n" * 2
    cases.append((f"capture-{selector == 'tree'}", conf, "/plants?tree=maple&tree=cedar&tree=cedar"))
for selector in ["ARGS_GET:tree|ARGS_GET:flower", '"ARGS_GET:/./"']:
    conf = base.replace("ARGS_GET:tree", selector)
    conf = conf.replace("setvar:TX.hit=+1,", "setvar:TX.leaf=%{MATCHED_VARS},setvar:TX.hit=+1,")
    conf += "SecRuleUpdateTargetByMsg plant-label TX:LeAf\n" * 2
    cases.append((f"plural-{len(cases)}", conf, "/plants?tree=maple&tree=cedar&flower=cedar"))
conf = (out / "replay-14.conf").read_text().replace("ARGS_GET:/^tree$/", "ARGS_GET:/./")
cases.append(("grouped", conf, "/plants?tree=maple&flower=maple&tree=cedar"))
native, rust = [], []
for name, conf, uri in cases:
    path = out / (name + ".conf")
    path.write_text(conf)
    a = subprocess.run(["/tmp/t2681-native", str(path), uri], check=True, capture_output=True, text=True).stdout
    b = subprocess.run(["target/debug/examples/query_tx_append", str(path), uri], check=True, capture_output=True, text=True).stdout
    native.append(name + " " + uri + "\n" + a)
    rust.append(name + " " + uri + "\n" + b)
    (root / "native-review.txt").write_text("\n".join(native))
    (root / "rust-review.txt").write_text("\n".join(rust))
    assert "LOAD 1" in a and "LOAD true" in b, (name, a, b)
    am = [line for line in a.splitlines() if line.startswith("MSG ")]
    bm = [line for line in b.splitlines() if line.startswith("MSG ")]
    if am != bm:
        (root / "native-review.txt").write_text("\n".join(native))
        (root / "rust-review.txt").write_text("\n".join(rust))
        raise AssertionError((name, am, bm))
(root / "native-review.txt").write_text("\n".join(native))
(root / "rust-review.txt").write_text("\n".join(rust))
print(f"{len(cases)} configurations/transactions agree on ordered messages and TX readback")

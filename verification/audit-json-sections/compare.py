"""Finite local public-API probe; preserves duplicate JSON keys and member order."""
import copy
import json
import os
import re
from pathlib import Path
import subprocess
import sys

class Pairs(list):
    pass

def normalized(raw):
    value = json.loads(raw, object_pairs_hook=Pairs)
    def walk(node):
        if isinstance(node, Pairs):
            return Pairs((key, "CLOCK" if key == "time_stamp" else
                          "DEPLOYMENT" if key == "server_id" else
                          "ENGINE" if key == "modsecurity" else walk(val))
                         for key, val in node)
        if isinstance(node, list):
            return [walk(v) for v in node]
        return node
    return walk(value)

def controls():
    # Normalization permits only documented clock/deployment/producer labels.
    sample = '{"transaction":{"unique_id":"garden","time_stamp":"a","server_id":"b","request":{"headers":{"X":"apple","X":"pear"}}}}'
    assert normalized(sample) == normalized(sample.replace('"a"', '"clock"'))
    for changed in [sample.replace('garden', 'other'), sample.replace('pear', 'fig'),
                    sample.replace('"X":"apple","X":"pear"', '"X":"pear","X":"apple"'),
                    sample.replace('"X":"apple",', ''),
                    sample.replace('"X":"pear"', '"x":"pear"')]:
        assert normalized(sample) != normalized(changed)
    try:
        normalized('{"transaction":')
    except json.JSONDecodeError:
        pass
    else:
        raise AssertionError("malformed JSON accepted")

if __name__ == "__main__":
    controls()
    output = Path(sys.argv[1])
    output.mkdir(parents=True, exist_ok=True)
    native, rust = sys.argv[2:4]
    env = dict(os.environ, TZ=":UTC", LC_ALL="C")
    parts = ["AZ", "ABZ", "AFZ", "ABFZ", "ABCDEFHIJKGZ", "ABIJDEFHZ",
             "DGIJKAZ", "ZKJIGDFBACEH", "ADZ", "AGZ", "AIZ", "AJZ", "AKZ", "ABCFHZ"]
    for selection, arguments in [(p, []) for p in parts] + [("ABFZ-octets", ["ABFZ", "octets"])]:
        observations = []
        for side, binary in [("native", native), ("rust", rust)]:
            result = subprocess.run([binary] + (arguments or [selection]), capture_output=True, env=env)
            (output / f"{selection}-{side}.stdout").write_bytes(
                re.sub(rb'"server_id":"[^"]*"', b'"server_id":"REDACTED_DEPLOYMENT"', result.stdout))
            (output / f"{selection}-{side}.stderr").write_bytes(result.stderr)
            assert result.returncode == 0 and not result.stderr, (selection, side, result)
            observations.append(normalized(result.stdout))
        assert observations[0] == observations[1], selection
        (output / f"{selection}-normalized.json").write_text(json.dumps(observations[0], indent=2))
    print(f"PASS {len(parts) + 1} paired cases; normalization and mutation controls passed")

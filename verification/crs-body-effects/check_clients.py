"""Actual executions validating the two local probes, including failure paths."""
import argparse
from pathlib import Path
import subprocess
import tempfile
from run import parse


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument("--rust", type=Path, required=True)
    parser.add_argument("--native", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="crs-body-kat-") as temp:
        config = Path(temp) / "known.conf"
        config.write_text("SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecResponseBodyLimit 8\nSecResponseBodyLimitAction ProcessPartial\n")
        for side in ("rust", "native"):
            command = [str(getattr(args, side).resolve()), str(config)]
            result = subprocess.run(command, input=b"known\ttext/plain\t10\n", capture_output=True, timeout=20)
            if result.returncode:
                raise AssertionError((side, result.stderr))
            rows = parse(result.stdout, ["known"])
            assert rows[("CONFIG",)] == ["true", "8"]
            assert rows[("SUBMIT", "known")] == ["known", "8", "0"]
            assert rows[("VALUE", "known", "RESPONSE_BODY")][-1] == b"pear pea".hex()
            assert rows[("PHASE", "known")][1:] == ["true"] * 5
            for invalid in (b"bad\n", b"bad\ttext/plain\t524290\n", b"bad\ttext/plain\tnot-a-number\n"):
                fault = subprocess.run(command, input=invalid, capture_output=True, timeout=20)
                assert fault.returncode != 0, (side, invalid)
            missing = subprocess.run([command[0], str(Path(temp) / "missing.conf")], capture_output=True, timeout=20)
            assert missing.returncode != 0, side
    print("both public clients: known-answer and four fault executions passed")

if __name__ == "__main__":
    main()

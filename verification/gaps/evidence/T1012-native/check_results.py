#!/usr/bin/env python3
"""Assert replayed public retained observations against measured v3.0.17 data."""

import argparse
from pathlib import Path
import tempfile


def compare(actual: Path, expected: Path) -> None:
    expected_files = sorted(expected.glob("*.retained"))
    if not expected_files:
        raise AssertionError(f"no expected retained observations in {expected}")
    actual_names = {path.name for path in actual.glob("*.retained")}
    expected_names = {path.name for path in expected_files}
    if actual_names != expected_names:
        raise AssertionError(
            f"retained case set differs: actual={sorted(actual_names)}, "
            f"expected={sorted(expected_names)}"
        )
    for reference in expected_files:
        observed = actual / reference.name
        if observed.read_bytes() != reference.read_bytes():
            raise AssertionError(f"public native observation mismatch: {reference.name}")


def mutation_kat(expected: Path) -> None:
    """A deliberately altered synthetic oracle must be detected by the checker."""
    with tempfile.TemporaryDirectory(prefix="t1012-mutated-expected-") as tmp:
        altered = Path(tmp)
        for source in expected.glob("*.retained"):
            (altered / source.name).write_bytes(source.read_bytes())
        victim = altered / "before.retained"
        if not victim.exists():
            raise AssertionError("mutation KAT requires before.retained")
        victim.write_bytes(victim.read_bytes().replace(b'fruit-6101', b'fruit-9999', 1))
        try:
            compare(expected, altered)
        except AssertionError:
            return
        raise AssertionError("checker accepted deliberately altered expected observation")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("actual", type=Path)
    parser.add_argument("expected", type=Path, nargs="?")
    args = parser.parse_args()
    if args.self_test:
        mutation_kat(args.actual)
        print("mutation KAT passed: altered expected observation was rejected")
    else:
        if args.expected is None:
            parser.error("expected directory is required unless --self-test is used")
        compare(args.actual, args.expected)
        print(f"matched {len(list(args.expected.glob('*.retained')))} retained observations")


if __name__ == "__main__":
    main()

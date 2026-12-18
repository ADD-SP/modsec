#!/usr/bin/env python3
"""Fail closed when the pinned CRS verification Python dependencies are absent or wrong."""

from importlib.metadata import PackageNotFoundError, version
import sys

EXPECTED = {"PyYAML": "6.0.2", "ruamel.yaml": "0.18.6"}


def main() -> int:
    failures = []
    for package, expected in EXPECTED.items():
        try:
            actual = version(package)
        except PackageNotFoundError:
            failures.append(f"{package}: missing (required {expected})")
            continue
        print(f"{package}=={actual}")
        if actual != expected:
            failures.append(f"{package}: found {actual}, required {expected}")
    if failures:
        print("Python verification environment is not ready:", file=sys.stderr)
        for failure in failures:
            print(f"  {failure}", file=sys.stderr)
        return 1
    try:
        import yaml
        from ruamel.yaml import YAML
    except ImportError as error:
        print(f"Pinned package import failed: {error}", file=sys.stderr)
        return 1
    assert yaml.__version__ == EXPECTED["PyYAML"]
    assert YAML is not None
    print("Dependency imports: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

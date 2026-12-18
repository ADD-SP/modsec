"""Reproduce the archived CWD mismatch without writing outside private fixtures."""
import pathlib
import shutil
import subprocess
import sys
import tempfile

out = pathlib.Path(sys.argv[1]).resolve()
out.mkdir(parents=True)
executable = str(pathlib.Path(sys.argv[2]).resolve())
for mode in ("different-cwd", "fixture-cwd"):
    with tempfile.TemporaryDirectory(prefix="audit-archived-") as temporary:
        base = pathlib.Path(temporary)
        root, cwd = base / "fixture", base / "cwd"
        root.mkdir()
        cwd.mkdir()
        actual_cwd = root if mode == "fixture-cwd" else cwd
        command = [executable, str(root), "directory-secondary"]
        result = subprocess.run(command, cwd=actual_cwd, capture_output=True, text=True)
        (out / f"{mode}.txt").write_text(f"COMMAND {command}\nCWD {actual_cwd}\nEXIT {result.returncode}\n{result.stdout}\nSTDERR\n{result.stderr}")
        assert result.returncode == 0 and "rules=0 " in result.stdout
        assert (root / "second.log").is_dir()
        assert (root / "index.log").read_bytes() == b""
        if mode == "different-cwd":
            assert len((cwd / "second.log").read_text().splitlines()) == 2
            assert len(list((root / "records").rglob("*-apple"))) == 1
            assert len(list((root / "records").rglob("*-pear"))) == 1
        else:
            assert not (root / "records").exists()
            assert not (cwd / "second.log").exists()
        shutil.copytree(base, out / f"{mode}-tree")
        print("PASS archived", mode)

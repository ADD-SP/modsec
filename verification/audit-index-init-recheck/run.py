"""Finite isolated paired matrix. Both sides receive identical absolute paths."""
import pathlib
import shutil
import subprocess
import sys
import tempfile

CASES = {
    "primary": ("index.log", None, "records", (), ()),
    "both": ("index.log", "second.log", "records", (), ()),
    "secondary-only": (None, "second.log", "records", (), ()),
    "storage-only": (None, None, "records", (), ()),
    "directory-primary": ("index.log", "second.log", "records", ("index.log",), ()),
    "directory-secondary": ("index.log", "second.log", "records", ("second.log",), ()),
    "directory-secondary-existing-storage": ("index.log", "second.log", "records", ("second.log", "records"), ()),
    "directory-secondary-only": (None, "second.log", "records", ("second.log",), ()),
    "missing-primary": ("missing/index.log", "second.log", "records", (), ()),
    "missing-secondary": ("index.log", "missing/second.log", "records", (), ()),
    "missing-secondary-only": (None, "missing/second.log", "records", (), ()),
    "blocked-secondary": ("index.log", "blocked/second.log", "records", (), ("blocked",)),
    "missing-storage-parent": ("index.log", "second.log", "missing/records", (), ()),
    "blocked-storage-parent": ("index.log", "second.log", "blocked/records", (), ("blocked",)),
    "file-storage": ("index.log", "second.log", "records", (), ("records",)),
    "both-directories": ("index.log", "second.log", "records", ("index.log", "second.log"), ()),
}

def main():
    output = pathlib.Path(sys.argv[1]).resolve()
    output.mkdir(parents=True)
    native, rust = map(str, map(pathlib.Path.resolve, map(pathlib.Path, sys.argv[2:4])))
    with tempfile.TemporaryDirectory(prefix="modsec-init-recheck-") as temporary:
        base = pathlib.Path(temporary)
        for name, (primary, secondary, storage, directories, files) in CASES.items():
            root = base / name
            config = "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\n"
            for directive, path in (("SecAuditLog", primary), ("SecAuditLog2", secondary), ("SecAuditLogStorageDir", storage)):
                if path is not None:
                    config += f"{directive} {root / path}\n"
            config_file = output / f"{name}.conf"
            config_file.write_text(config)
            for side, executable in (("native", native), ("rust", rust)):
                root.mkdir(mode=0o700)
                for path in directories:
                    (root / path).mkdir()
                for path in files:
                    (root / path).write_bytes(b"garden\n")
                # Deliberately different CWD: absolute configs cannot select stray files.
                result = subprocess.run([executable, str(config_file), str(root)], cwd=base, capture_output=True, text=True)
                (output / f"{name}-{side}.txt").write_text(f"EXIT {result.returncode}\n{result.stdout}STDERR\n{result.stderr}")
                shutil.copytree(root, output / f"{name}-{side}-tree")
                shutil.rmtree(root)

if __name__ == "__main__":
    main()

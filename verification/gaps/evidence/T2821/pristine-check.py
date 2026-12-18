"""Compare the installed reference sources to the Appendix A source archive."""
import pathlib
import tarfile

root = pathlib.Path('/opt/modsecurity-3.0.17')
count = 0
differences = []
with tarfile.open('/opt/modsecurity-v3.0.17.tar.gz') as archive:
    for member in archive:
        path = pathlib.PurePosixPath(member.name)
        relative = pathlib.PurePosixPath(*path.parts[1:])
        if member.isfile() and relative.parts and relative.parts[0] in ('src', 'headers') and relative.suffix in ('.cc', '.h', '.ll', '.yy'):
            installed = root / str(relative)
            count += 1
            if not installed.exists() or installed.read_bytes() != archive.extractfile(member).read():
                differences.append(str(relative))
print('Archive-to-installed-source files compared:', count)
print('Differences:', differences)
assert count > 400 and not differences

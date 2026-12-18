"""Local finite visibility comparison; native and Rust reuse identical paths."""
import pathlib
import shutil
import subprocess
import sys
import tempfile


def check(case, level, native, rust, native_log, rust_log):
    assert 'LOAD 0\n' in native
    if case == 'parent-file':
        assert 'DIAGNOSTIC Not able to create directory:' in native
    else:
        assert 'DIAGNOSTIC \n' in native
    assert native.count('logging=1') == 2
    assert rust.count('logging=Ok(Continue)') == 2
    assert rust.count('\nDIAGNOSTIC ') == (case == 'parent-file')
    assert rust.count('RUNTIME DIAGNOSTIC ') == (2 if case == 'storage-file' else 0)
    for log in [native_log, rust_log]:
        assert log.count('Cannot save the audit log:') == (2 if case == 'storage-file' and level == '1' else 0)
        if case == 'storage-file' and level == '1':
            assert log.count('Not a directory') == 2
    if case == 'storage-file' and level == '1':
        for identity in ['apple', 'pear']:
            assert any(identity in line and 'Cannot save the audit log:' in line for line in native_log.splitlines())
        # Rust uses observer transaction IDs, not caller unique IDs, in debug text.
        lines = [line for line in rust_log.splitlines() if 'Cannot save the audit log:' in line]
        assert len({line.split()[0] for line in lines}) == 2


def main():
    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True)
    native, rust = [str(pathlib.Path(p).resolve()) for p in sys.argv[2:4]]
    with tempfile.TemporaryDirectory(prefix='modsec-visibility-') as temp:
        base = pathlib.Path(temp)
        count = 0
        kat = False
        for case in ['healthy', 'storage-file', 'parent-file']:
            for level in ['omitted', '0', '1']:
                name = f'{case}-{level}'
                root = base / 'root'
                storage = root / ('records/child' if case == 'parent-file' else 'records')
                config = ('SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\n'
                          f'SecAuditLog {root}/index.log\nSecAuditLog2 {root}/second.log\nSecAuditLogStorageDir {storage}\n')
                if level != 'omitted':
                    config += f'SecDebugLog {root}/debug.log\nSecDebugLogLevel {level}\n'
                conf = out / f'{name}.conf'
                conf.write_text(config)
                receipts, logs = [], []
                for side, executable in [('native', native), ('rust', rust)]:
                    root.mkdir(mode=0o700)
                    if case != 'healthy':
                        (root / 'records').write_bytes(b'garden\n')
                    result = subprocess.run([executable, str(conf), str(root)], cwd=base, capture_output=True, text=True)
                    assert result.returncode == 0, result
                    receipt = result.stdout
                    (out / f'{name}-{side}.stdout').write_text(receipt)
                    (out / f'{name}-{side}.stderr').write_text(result.stderr)
                    log = (root / 'debug.log').read_text() if level != 'omitted' else ''
                    receipts.append(receipt)
                    logs.append(log)
                    if case != 'healthy':
                        assert (root / 'records').read_bytes() == b'garden\n'
                        assert (root / 'index.log').read_bytes() == b''
                        assert (root / 'second.log').read_bytes() == b''
                    else:
                        assert (root / 'index.log').read_bytes() == b''
                        rows = (root / 'second.log').read_text().splitlines()
                        assert len(rows) == 2
                        assert all(identity in row for identity, row in zip(['apple', 'pear'], rows))
                        assert len(list((root / 'records').rglob('*-apple'))) == 1
                        assert len(list((root / 'records').rglob('*-pear'))) == 1
                    shutil.copytree(root, out / f'{name}-{side}-tree')
                    shutil.rmtree(root)
                check(case, level, *receipts, *logs)
                if case == 'storage-file' and level == '1':
                    for corrupted in [('', logs[1]), (logs[0], '')]:
                        try:
                            check(case, level, *receipts, *corrupted)
                        except AssertionError:
                            pass
                        else:
                            raise AssertionError('missing-log corruption was not detected')
                    kat = True
                count += 1
        assert kat
        print(f'PASS {count} paired cases / {count * 2} transactions per engine; two missing-log KAT corruptions rejected')


if __name__ == '__main__':
    main()

"""Pinned official REG execution in per-side disposable, network-denied roots.

This is a reproducibility boundary for the installed immutable inventory, not an
admission sandbox for user-supplied SecLang. No upstream byte is rewritten.
"""
from __future__ import annotations
import ctypes
import hashlib
import json
import os
from pathlib import Path
import resource
import shutil
import subprocess
import tarfile
import tempfile

ARCHIVE = Path('/opt/modsecurity-v3.0.17.tar.gz')
ARCHIVE_HASH = 'f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50'
SOURCE = Path('/opt/modsecurity-3.0.17')


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify_originals(root):
    """Require exact Appendix A inventory and resource bytes, including modes."""
    if digest(ARCHIVE.read_bytes()) != ARCHIVE_HASH:
        raise ValueError('untrusted reference archive')
    with tarfile.open(ARCHIVE) as archive:
        expected = {}
        resources = {}
        for member in archive.getmembers():
            name = member.name.split('/', 1)[-1]
            if member.isfile() and name.startswith('test/test-cases/'):
                data = archive.extractfile(member).read()
                installed = SOURCE / name
                if installed.read_bytes() != data:
                    raise ValueError('modified installed resource: ' + name)
                resources[name] = dict(sha256=digest(data), mode=oct(member.mode))
                if name.startswith('test/test-cases/regression/') and name.endswith('.json'):
                    expected[name.removeprefix('test/test-cases/regression/')] = digest(data)
        actual = {str(p.relative_to(root)): digest(p.read_bytes()) for p in root.rglob('*.json')}
        if actual != expected:
            raise ValueError('complete mode requires the exact original REG inventory')
    return resources


def eligibility(case, http_version_token=None):
    """Only remote-fetch originals are held; never replace remote resources.

    All 780 enabled/version/resource controls remain in records. Upstream reads
    version_min/max but does not consult either during REG execution. Resource
    availability is reported independently of actual load/transaction attempts.
    """
    rules = '\n'.join(case['rules'])
    if any(line.lower().startswith('secremoterules ') for line in case['rules']):
        return 'external_resource_requires_forbidden_traffic'
    if '@ipmatchfromfile http' in rules.lower():
        return 'external_resource_requires_forbidden_traffic'
    return None


class IsolatedRunner:
    """Run unchanged local fixtures with the same initial filesystem per side."""
    def __init__(self, output, binaries):
        if os.geteuid() != 0:
            raise ValueError('complete mode needs chroot privilege; no unsafe fallback')
        self.base = Path(tempfile.mkdtemp(prefix='reg-roots-'))
        self.template = self.base / 'template'
        self.template.mkdir()
        self.output = output
        self.commands = []
        self.binary_names = {}
        for index, binary in enumerate([*binaries, Path('/bin/echo'), Path('/bin/sh')]):
            name = '/clients/' + str(index) if index < len(binaries) else str(binary)
            self.copy_binary(Path(binary), name)
            self.binary_names[str(binary)] = name
        # Native random/clock behavior remains native; no deterministic bytes
        # replace engine outputs. Both sides see this same image passwd fixture.
        self.copy(Path('/etc/passwd'), '/etc/passwd')
        self.copy(Path('/etc/ld.so.cache'), '/etc/ld.so.cache')
        self.copy(Path('/etc/localtime'), '/etc/localtime')
        # TZ=UTC is a named zone for the public Rust clock API, not a POSIX
        # fallback. Supply identical real TZif bytes to both confined clients.
        timezone = Path('/usr/share/zoneinfo/UTC')
        self.copy(timezone, '/usr/share/zoneinfo/UTC')
        self.environment_files = {'/usr/share/zoneinfo/UTC': dict(sha256=digest(timezone.read_bytes()))}
        shutil.copytree(SOURCE / 'test/test-cases', self.template / 'test/test-cases')
        self.capabilities = self.reference_capabilities()
        # Resolve and configure before forking; fail closed when unavailable.
        self.seccomp = ctypes.CDLL('libseccomp.so.2', use_errno=True)
        self.seccomp.seccomp_init.argtypes = [ctypes.c_uint32]
        self.seccomp.seccomp_init.restype = ctypes.c_void_p
        self.seccomp.seccomp_rule_add.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_int, ctypes.c_uint]
        self.seccomp.seccomp_load.argtypes = [ctypes.c_void_p]
        self.seccomp.seccomp_release.argtypes = [ctypes.c_void_p]
        self.seccomp.seccomp_syscall_resolve_name.argtypes = [ctypes.c_char_p]

    def copy(self, source, destination):
        target = self.template / destination.lstrip('/')
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target, follow_symlinks=True)

    def copy_binary(self, source, destination):
        self.copy(source, destination)
        for line in subprocess.check_output(['ldd', str(source)], text=True).splitlines():
            for token in line.split():
                if token.startswith('/'):
                    self.copy(Path(token), token)

    @staticmethod
    def reference_capabilities():
        config = (SOURCE / 'Makefile').read_text()
        features = {}
        for feature, names in {'libxml2':['WITH_LIBXML2'], 'lua':['WITH_LUA'], 'curl':['WITH_CURL'], 'ssdeep':['WITH_SSDEEP'], 'geoip':['WITH_GEOIP'], 'maxmind':['WITH_MAXMIND'], 'geoip-or-maxmind':['WITH_GEOIP','WITH_MAXMIND']}.items():
            features[feature] = any('-D' + name + ' ' in config for name in names)
        return features

    def enter(self, root):
        ctx = self.seccomp.seccomp_init(0x7fff0000)  # SCMP_ACT_ALLOW
        if not ctx:
            raise OSError('seccomp_init')
        try:
            # No inherited sockets; forbid creating or connecting any socket.
            # Local subprocesses (the original inspectFile/exec fixtures) keep
            # this filter across exec. Redirect URLs are returned as data only.
            for name in (b'socket', b'socketpair', b'connect'):
                number = self.seccomp.seccomp_syscall_resolve_name(name)
                if number < 0 or self.seccomp.seccomp_rule_add(ctx, 0x50001, number, 0):
                    raise OSError('seccomp_rule_add')
            if self.seccomp.seccomp_load(ctx):
                raise OSError('seccomp_load')
        finally:
            self.seccomp.seccomp_release(ctx)
        resource.setrlimit(resource.RLIMIT_FSIZE, (32 * 1024 * 1024, 32 * 1024 * 1024))
        resource.setrlimit(resource.RLIMIT_CPU, (25, 25))
        os.chroot(root)
        os.chdir('/test')
        os.setgroups([])
        os.setgid(65534)
        os.setuid(65534)

    def run(self, case_id, side, command, **kwargs):
        root = self.base / 'current'
        shutil.copytree(self.template, root, copy_function=os.link)
        (root / 'tmp/test').mkdir(parents=True)
        for path in (root / 'tmp', root / 'tmp/test', root / 'test'):
            path.chmod(0o777)
        jail_command = [self.binary_names[command[0]], *command[1:]]
        command_record = dict(case_id=case_id, side=side, command=jail_command,
                              cwd='/test', uid=65534, network='seccomp socket/socketpair/connect EPERM',
                              environment=dict(MODSECURITY='ModSecurity v3.0.17 regression tests', TZ='UTC'))
        self.commands.append(command_record)
        try:
            child = subprocess.run(jail_command, preexec_fn=lambda: self.enter(str(root)),
                                   env={'PATH':'/bin', 'TZ':'UTC', **command_record['environment']}, **kwargs)
            return child
        finally:
            effects = []
            for path in sorted(root.rglob('*')):
                if path.is_file() and (path.is_relative_to(root/'tmp') or path.parent == root/'test'):
                    effects.append(dict(path='/' + str(path.relative_to(root)), mode=oct(path.stat().st_mode & 0o777), bytes_hex=path.read_bytes().hex()))
            dest = self.output / 'effects' / case_id / (side + '.json')
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_text(json.dumps(effects, indent=2) + '\n')
            shutil.rmtree(root)

    def close(self):
        shutil.rmtree(self.base)

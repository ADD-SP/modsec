#!/bin/bash
set -eu
printf 'recorded_utc='; date -u +%FT%TZ
printf 'workspace_revision='; git -C /workspace rev-parse HEAD
uname -srm
g++ --version | head -1
pkg-config --modversion modsecurity
pkg-config --cflags --libs modsecurity
pkg-config --variable=prefix modsecurity
sha256sum /opt/modsecurity-v3.0.17.tar.gz /usr/local/lib/libmodsecurity.so.3
ldd ./native
printf '\nNative build settings and optional features:\n'
grep -E '^(CFLAGS|CXXFLAGS) = ' /opt/modsecurity-3.0.17/Makefile
grep -E '^#define.*(WITH_|PCRE|YAJL|LMDB|CURL|LIBXML|GEOIP|SSDEEP)' /opt/modsecurity-3.0.17/src/config.h || true
python3 provenance.py

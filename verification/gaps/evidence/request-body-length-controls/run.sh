#!/bin/bash
set -euo pipefail
here=$(cd -- "$(dirname -- "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp "$here/native.cpp" "$tmp/native.cpp"
for f in "$here"/*.rules; do cp "$f" "$tmp/$(basename "$f")"; done
g++ -std=c++17 "$tmp/native.cpp" $(pkg-config --cflags --libs modsecurity) -o "$tmp/native"
printf 'pkg-config version: '; pkg-config --modversion modsecurity
printf 'source checksum: '; sha256sum "$tmp/native.cpp" | sed "s|$tmp/native.cpp|native.cpp|"
for r in zero empty four; do for case in omitted empty pear quince; do
  case "$case" in omitted) mode=omitted; body='';; empty) mode=present; body='';; *) mode=present; body=$case;; esac
  printf '\n===== rule=%s case=%s =====\n' "$r" "$case"
  "$tmp/native" "$tmp/$r.rules" "$mode" "$body"
done; done
for case in omitted empty pear quince; do
 case "$case" in omitted) mode=omitted; body='';; empty) mode=present; body='';; *) mode=present; body=$case;; esac
 printf '\n===== phase1-only rule case=%s =====\n' "$case"
 "$tmp/native" "$tmp/phase1.rules" "$mode" "$body"
done
for r in phase1-zero phase1; do for case in omitted empty pear quince; do
 case "$case" in omitted) mode=omitted; body='';; empty) mode=present; body='';; *) mode=present; body=$case;; esac
 printf '\n===== rule=%s case=%s =====\n' "$r" "$case"
 "$tmp/native" "$tmp/$r.rules" "$mode" "$body"
done; done

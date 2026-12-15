#!/bin/bash
set -u
printf 'pkg-config version: '; pkg-config --modversion modsecurity
printf 'source checksum: '; sha256sum /tmp/native.cpp
for r in zero empty four; do for case in omitted empty pear quince; do
  case "$case" in omitted) mode=omitted; body='';; empty) mode=present; body='';; *) mode=present; body=$case;; esac
  printf '\n===== rule=%s case=%s =====\n' "$r" "$case"
  /tmp/native "/tmp/length-controls/$r.rules" "$mode" "$body"
done; done
for case in omitted empty pear quince; do
 case "$case" in omitted) mode=omitted; body='';; empty) mode=present; body='';; *) mode=present; body=$case;; esac
 printf '\n===== phase1-only rule case=%s =====\n' "$case"
 /tmp/native /tmp/length-controls/phase1.rules "$mode" "$body"
done
for r in phase1-zero phase1; do for case in omitted empty pear quince; do
 case "$case" in omitted) mode=omitted; body='';; empty) mode=present; body='';; *) mode=present; body=$case;; esac
 printf '\n===== rule=%s case=%s =====\n' "$r" "$case"
 /tmp/native "/tmp/length-controls/$r.rules" "$mode" "$body"
done; done

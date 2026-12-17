#!/bin/bash
set -euo pipefail
p=$(cd "$(dirname "$0")" && pwd)
endpoint=${1:?endpoint}
rust=${2:?rust executable}
cd "$p"
sha256sum *.conf *.tsv > "$endpoint.inputs-before.sha256"
for conf in duplicate literal peach-bare peach-literal lychee-bare lychee-literal peach-plain; do
 "$p/native" "$p/$conf.conf" "$p/$conf.tsv" > "$conf.native-$endpoint.raw" 2> "$conf.native-$endpoint.stderr"
 "$rust" "$p/$conf.conf" "$p/$conf.tsv" > "$conf.rust-$endpoint.raw" 2> "$conf.rust-$endpoint.stderr"
done
sha256sum *.conf *.tsv > "$endpoint.inputs-after.sha256"
cmp "$endpoint.inputs-before.sha256" "$endpoint.inputs-after.sha256"

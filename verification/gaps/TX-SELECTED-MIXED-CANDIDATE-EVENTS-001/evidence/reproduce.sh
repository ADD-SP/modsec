#!/bin/bash
set -euo pipefail
root=/tmp/paired2057
repo=${1:-/workspace}
source_dir=$(cd "$(dirname "$0")" && pwd)
rm -rf "$root"
mkdir -p "$root"
cp "$source_dir"/*.conf "$source_dir"/*.py "$source_dir"/*.cpp "$source_dir"/*.rs "$source_dir"/Cargo.lock "$source_dir"/run.sh "$root/"
for side in pre post; do
 git clone --shared --no-checkout "$repo" "$root/$side"
 sha=9a5ce761285a5c3aaa784096008d2a3de7e8cc4e
 if [[ "$side" = post ]]; then sha=d8cae41c589cbabd4c8ca4abb543a5bda30a27cf; fi
 git -C "$root/$side" checkout --detach "$sha"
 git -C "$root/$side" status --porcelain > "$root/$side-status-before.txt"
done
python3 "$root/generate.py"
python3 "$root/newcases.py"
bash "$root/run.sh"
python3 "$root/analyze.py"

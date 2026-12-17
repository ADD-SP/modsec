#!/bin/bash
set -eu
root=$(cd "$(dirname "$0")" && pwd)
rust=$1
native=$2
label=$3
mkdir -p "$root/raw"
for file in "$root"/rules/*.conf; do
 n=$(basename "$file" .conf)
 inputs="$root/inputs.tsv"
 if [[ "$n" == public* ]]; then inputs="$root/public.tsv"; fi
 "$rust" "$file" "$inputs" > "$root/raw/$label-$n.out" 2> "$root/raw/$label-$n.raw"
 if [[ "$label" == before ]]; then
 "$native" "$file" "$inputs" > "$root/raw/native-$n.out" 2> "$root/raw/native-$n.raw"
 fi
done

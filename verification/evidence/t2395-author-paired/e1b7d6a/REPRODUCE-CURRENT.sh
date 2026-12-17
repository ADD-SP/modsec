#!/bin/bash
set -euo pipefail
# Source repository with the two named commits must be present at /workspace.
E=$(pwd)
ROOT=/tmp/t2395-author-pair.Jq0wJH
# Inputs contain this explicit private output root. Never reuse append sinks.
test "$E" = "$ROOT"
test ! -e before-source && test ! -e after-source
mkdir -p before after
! compgen -G "$ROOT/native-*.log" >/dev/null
for endpoint in before after; do
  if [ "$endpoint" = before ]; then SHA=6e6375f5c77fc0be2dce8cd05a9a1dd97f987b21; else SHA=e1b7d6a99b0a1c90ce39854a7f11bf353fbe634e; fi
  git clone -q --shared --no-checkout /workspace "$endpoint-source"
  git -C "$endpoint-source" checkout -q --detach "$SHA"
  test "$(git -C "$endpoint-source" rev-parse HEAD)" = "$SHA"
  test -z "$(git -C "$endpoint-source" status --porcelain --untracked-files=no)"
done
sha256sum -c inputs-sha256.txt
bash run-pair.sh
python3 assert_after.py "$PWD"
python3 - <<'PY'
import re
from pathlib import Path
s=Path('before/native-public.txt').read_text()
assert len(re.findall(r'^\S+ (phase[1-4]|logging) 1$',s,re.M))==60
print('PASS native 60 phase/logging receipts = 1')
PY

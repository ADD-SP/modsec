#!/bin/bash
set -euo pipefail
# Place this evidence directory at /tmp/t1666-response-study/evidence.
# REPO must contain both exact commits. Never use moving HEAD.
REPO=${1:-/workspace}
ROOT=/tmp/t1666-response-study
mkdir -p "$ROOT/before" "$ROOT/after"
git -C "$REPO" archive 805b512e242e260c2eeb25490431dccc6da6cac4 | tar -x -C "$ROOT/before"
git -C "$REPO" archive e4b3a57e6a8dc5ec2e9a7a722d617e3323f328b5 | tar -x -C "$ROOT/after"
bash "$ROOT/evidence/build.sh"
bash "$ROOT/evidence/provenance.sh"
python3 "$ROOT/evidence/source-provenance.py"
python3 "$ROOT/evidence/execute.py"
python3 "$ROOT/evidence/normalize.py"

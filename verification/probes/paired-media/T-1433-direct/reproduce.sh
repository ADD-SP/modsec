#!/bin/sh
set -eu
cd "$(dirname "$0")"
g++ -std=c++17 -Wall -Wextra -Werror native.cpp -o native $(pkg-config --cflags --libs modsecurity) >build.stdout 2>build.stderr
./native "$PWD/shared.conf" "$PWD/inputs.tsv" defer-p4 >native.stdout 2>native.stderr
cd /workspace
cargo run --locked -p modsec --example response_body_macro_replay -- verification/probes/paired-media/T-1433-direct/shared.conf verification/probes/paired-media/T-1433-direct/inputs.tsv submit-skip-p4 > verification/probes/paired-media/T-1433-direct/rust-submit.stdout 2> verification/probes/paired-media/T-1433-direct/rust-submit.stderr
cargo run --locked -p modsec --example response_body_macro_replay -- verification/probes/paired-media/T-1433-direct/shared.conf verification/probes/paired-media/T-1433-direct/inputs.tsv attach-skip-p4 > verification/probes/paired-media/T-1433-direct/rust-attach.stdout 2> verification/probes/paired-media/T-1433-direct/rust-attach.stderr

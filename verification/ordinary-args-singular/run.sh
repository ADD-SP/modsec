#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../.."
c++ verification/ordinary-args-singular/native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/t2606-native
queries=( '/garden?fern=plum&oak=rose&fern=rosebud' '/garden?a=rose&b=rosemary' '/garden?b=rosemary&a=rose' '/garden?a=rose&a=rosemary' '/garden?a=rosemary&a=rose' '/garden?a=plum&b=rose&c=rosemary' '/garden?a=rose&b=plum' '/garden?a=plum&b=rose' '/garden?a=rose&a=plum' '/garden?a=plum&a=rose' '/garden?a=rose&a=rose' '/garden?a=plum' '/garden' '/garden?a=&b=rose' '/garden?fern=rose&oak=rosemary&fern=rosebud' )
for target in ARGS ARGS:a ARGS_GET; do
  echo "TARGET $target"
  if [[ ${1:-native} == native ]]; then
    /tmp/t2606-native "$target" "${queries[@]}"
  else
    cargo run -p modsec --example ordinary_args_singular --locked -- "$target" "${queries[@]}"
  fi
done

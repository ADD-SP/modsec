#!/bin/bash
set -e
run(){ local engine=$1 nf=$2 lim=$3 action=$4 ct=$5 n=$6; cfg="SecRuleEngine $engine\nSecRequestBodyAccess On\nSecRequestBodyNoFilesLimit $nf\nSecRequestBodyLimit $lim\nSecRequestBodyLimitAction $action\nSecRule REQBODY_ERROR \"!@eq 0\" \"id:9,phase:2,deny,status:400\"\n"; printf '%b' "$cfg" >/tmp/cfg; printf '%-12s nf=%-4s lim=%-4s action=%-13s ct=%-12s n=%-3s ' "$engine" "$nf" "$lim" "$action" "$ct" "$n"; /tmp/native "$(cat /tmp/cfg)" "$engine" "$ct" "$n" | tail -1; }
for ct in default application/x-www-form-urlencoded; do for n in 2 3 4; do run On 3 0 Reject "$ct" $n; done; done
# Omitted directive: native default is unset (no added NoFiles cap). Keep a
# phase-2 REQBODY_ERROR rule so any native processor error is host-visible.
cfg=$'SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 0\nSecRule REQBODY_ERROR "!@eq 0" "id:9,phase:2,deny,status:400"\n'
for n in 2 4 4096; do printf 'On omitted nf limit len=%-4s ' "$n"; /tmp/native "$cfg" On application/x-www-form-urlencoded "$n" | tail -1; done
run On 3 5 Reject application/x-www-form-urlencoded 4
run On 3 5 Reject application/x-www-form-urlencoded 6
run On 3 0 ProcessPartial application/x-www-form-urlencoded 4
run DetectionOnly 3 0 Reject application/x-www-form-urlencoded 4
run Off 3 0 Reject application/x-www-form-urlencoded 4
for v in Off -1 nope; do cfg="SecRuleEngine On\nSecRequestBodyNoFilesLimit $v\n"; echo -n "invalid=$v "; /tmp/native "$cfg" On default 1 | head -1; done

# T-1378: retained REQBODY_ERROR flag on JSON no-files policy failure

This addendum addresses the flag only. It does not change body inspection, parser status, diagnostic text, or the no-files policy. Rust reproduction source SHA: `e9df28a7cd0a5a1977758e86d0dd4375339096ed`. The original T-1318 fixture and limitations remain in force.

## Reproduction

The shared physical `reqbody-error-native.conf` explicitly sets body access, total cap 1024, no-files cap 16, Reject policy, phase-1 JSON selection, phase-2 REQBODY_ERROR snapshot/logdata, and phase-5 direct consumption. There is no connection phase. The public C++17 client sends POST /fruit?q=plum HTTP/1.1, adds Content-Type then exact Content-Length, and retains public native RuleMessage logdata and host intervention observations. It uses unchanged installed public ModSecurity v3.0.17 from /usr/local; source archive SHA256: f283b33d5c21130fd3a15c84a93a1abe12bd1949edaf44288b12af571b671a50.

```sh
g++ -std=c++17 -Wall -Wextra -Werror verification/gaps/t1318/inbound-error-native.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/native-error
/tmp/native-error verification/gaps/t1318/reqbody-error-native.conf "$PWD/verification/gaps/t1318" > /tmp/native.out 2>/tmp/native.err
cargo test -p modsec --test request_fields json_no_files_policy_failure_is_directly_consumable_without_host_intervention --locked -- --exact
```

Native cases include pear exactly at cap (16 bytes), peach and grape over cap (17 bytes), fresh pear, and unselected text/plain peach. The retained native client is rerun against the same rules with a cap-17 config: both 17-byte peach and grape are accepted with `error=0;message=`. Paired raw outputs are `reqbody-error-native.stdout` (cap 16) and `reqbody-error-native-cap17.stdout` (cap 17), with matching stderr files; earlier T-1318 evidence includes below-cap fig. Rust permanent regression exercises cap16 pear and peach; direct REQBODY_ERROR condition consumption in phase2 and 5; exact retained logdata; Continue host outcomes; and no parsed over-limit fields.

## Observation and fix

Native public message logdata for peach is `error=1;message=Request body excluding files is bigger than the maximum expected.`; phase-5 direct use is `error=1`. Pear and unselected plain peach are `error=0;message=`. Native body processing returns 1 with no intervention, status 200.

Before this fix Rust typed access and condition matching were true for over-cap peach, but retained logdata expanded the flag as `0`: the transaction macro path did not project REQBODY_ERROR. Rust now retains absent/false/true macro state and updates it from body inspection and final body error, independently of processor error status. Regression checks condition, exact logdata, phase 5, host Continue, no over-limit parsed field, and false pear control.

Raw native output and stderr are reqbody-error-native.stdout/stderr. This is author verification, not independent review. No XML, multipart, response-body inspection, or total-limit failure is claimed.

Cap boundary follow-up: `grape.json` is exactly 17 bytes (no trailing newline). The public native run confirms cap16 grape logs `error=1` plus the same no-files message and phase-5 `error=1`; cap17 peach and grape both log `error=0;message=`.

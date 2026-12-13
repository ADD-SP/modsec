#!/bin/sh
# Fixed, benign SecLang parser probes against the locally installed v3.0.17 checker.
set -eu
command -v modsec-rules-check >/dev/null
modsec-rules-check 'SecRule ARGS "@streq benign" "id:900101,phase:2,t:none,pass"'
modsec-rules-check "SecRule ARGS '@contains benign' \"id:900102,phase:2,t:none,t:lowercase,pass\""
modsec-rules-check 'SecRule REMOTE_ADDR "@streq 127.0.0.1" "id:900103,phase:1,pass,initcol:ip=%{REMOTE_ADDR},setvar:ip.spruce=+1,log"'

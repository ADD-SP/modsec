Public native paired evidence — T-677
Environment: local unmodified /opt/modsecurity-3.0.17, pkg-config modsecurity=3.0.17; C++17; only synthetic Fruit-One=apple and Fruit-Two=pear request headers.
C++ source: /tmp/probe.cpp (copied verbatim below). Compile: g++ -std=c++17 /tmp/probe.cpp $(pkg-config --cflags --libs modsecurity) -o /tmp/probe
Public API invocation: RulesSet::loadFromUri(local_path), Transaction::processURI("/", "GET", "1.1"), add two headers, processRequestHeaders(), Transaction::intervention().
Rule chain:
SecRuleEngine On
SecRule REQUEST_HEADERS:Fruit-One "@streq apple" "id:1,phase:1,deny,status:470,chain"
SecRule REQUEST_HEADERS:Fruit-Two "@streq pear" "chain"
SecRule MATCHED_VAR "@streq pear"
Observed C++: load=1; uri=1; intervention=1,status=470.
Discriminator changing final operator target to apple: load=1; uri=1; intervention=0,status=0. This establishes final MATCHED_VAR is pear (not first link apple).
Changing final variable to MATCHED_VAR_NAME and target REQUEST_HEADERS:Fruit-Two: load=1; uri=1; intervention=1,status=470.
Rust counterpart: existing test persistent_collection_integration_tests::matched_var_advances_to_each_successful_chain_link with TX:first=apple, TX:second=pear and final MATCHED_VAR @streq pear, denying with status 470. Command cargo test -p modsec matched_var_advances_to_each_successful_chain_link --locked: passed (1 test).
Limit: confirms core advancement and name discriminator. Separate missing/typed-invalid/reversed controls were not performed by this native probe; broader final regression testing remains required.

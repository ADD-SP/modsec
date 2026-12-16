from pathlib import Path
p=Path('/tmp/t1668-pair')
s=(p/'clients/rust.rs').read_text().replace('println!("load=ok");','println!("load=ok");')
s=s.replace('let rules=match', 'println!("source={}", hex(&source));\n let rules=match')
s=s.replace('for m in tx.messages()', '''if outcome.is_ok() {println!("body={:?}",tx.process_request_body()); println!("response_headers={:?}",tx.process_response_headers()); println!("response_body={:?}",tx.process_response_body()); println!("logging={:?}",tx.process_logging());}
 for key in ["TX.copy", "TX.fruit"] { println!("value={key}|{:?}",tx.tx_get(key)); }
 for m in tx.messages()''')
(p/'clients/rust.rs').write_text(s)
s=(p/'clients/native.cpp').read_text().replace('modsecurity::ModSecurity engine;', 'std::ifstream source(argv[1]); std::ostringstream bytes; bytes<<source.rdbuf(); std::cout<<"source="<<hex(bytes.str())<<"\\n";\n modsecurity::ModSecurity engine;')
s=s.replace('for(const auto& m:tx.m_rulesMessages)', 'std::cout<<"body="<<tx.processRequestBody()<<"\\nresponse_headers="<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\\nresponse_body="<<tx.processResponseBody()<<"\\nlogging="<<tx.processLogging()<<"\\n";\n for(const auto& m:tx.m_rulesMessages)')
(p/'clients/native.cpp').write_text(s)
(p/'transactions.txt').write_text('PATCH /orchard\nGET /orchard\nPATCH /orchard\n')

#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
static std::string profile(std::string bytes, const std::string &name) {
 if(name=="lf") return bytes;
 if(name=="crlf") { std::string out; for(char c:bytes) { if(c=='\n') out+='\r'; out+=c; } return out; }
 if(name=="no-final-newline") { if(!bytes.empty() && bytes.back()=='\n') bytes.pop_back(); return bytes; }
 if(name=="quoted") { auto at=bytes.find("REQUEST_URI\n"); if(at!=std::string::npos) bytes.replace(at,12,"\"REQUEST_URI\"\n"); return bytes; }
 if(name=="missing") { auto at=bytes.find(" REQUEST_URI\n"); if(at!=std::string::npos) bytes.erase(at,12); return bytes; }
 return {};
}
int main(int argc, char **argv) {
 if(argc != 3) return 2;
 std::ifstream in(argv[1], std::ios::binary); std::ostringstream b; b << in.rdbuf();
 auto bytes=profile(b.str(),argv[2]); if(bytes.empty()) return 3; modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 int loaded=rules.load(bytes.c_str()); std::cout<<"version="<<engine.whoAmI()<<" load="<<loaded<<" error="<<rules.getParserError()<<"\n";
 if(loaded<0) return 0;
 for(int i=0;i<2;i++){ modsecurity::Transaction tx(&engine,&rules,nullptr); tx.processURI("/fruit","GET","HTTP/1.1"); tx.processRequestHeaders();
 std::cout<<"fresh="<<i<<" messages="<<tx.m_rulesMessages.size(); for(auto &m:tx.m_rulesMessages) std::cout<<" id="<<m.m_rule.m_ruleId; std::cout<<"\n"; }
}

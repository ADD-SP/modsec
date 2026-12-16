#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
std::string hex(const std::string& s) { std::ostringstream o; for(unsigned char c:s) o<<std::hex<<std::setw(2)<<std::setfill('0')<<int(c); return o.str(); }
int main(int argc,char** argv) {
 if(argc!=3) return 2;
 std::ifstream source(argv[1]); std::ostringstream bytes; bytes<<source.rdbuf(); std::cout<<"source="<<hex(bytes.str())<<"\n";
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout<<"version="<<engine.whoAmI()<<"\n";
 int load=rules.loadFromUri(argv[1]); std::cout<<"load="<<load<<"\n";
 if(load<0) {std::cout<<"error="<<rules.m_parserError.str()<<"\n"; return 0;}
 std::ifstream input(argv[2]); std::string line; int n=0;
 while(std::getline(input,line)) { std::istringstream i(line);std::string method,uri; i>>method>>uri;
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
 int u=tx.processURI(uri.c_str(),method.c_str(),"1.1");
 int h=tx.processRequestHeaders();
 std::cout<<"tx="<<n++<<" method="<<method<<" connection="<<c<<" uri="<<u<<" headers="<<h<<"\n";
 std::cout<<"body="<<tx.processRequestBody()<<"\nresponse_headers="<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\nresponse_body="<<tx.processResponseBody()<<"\nlogging="<<tx.processLogging()<<"\n";
 for(const auto& m:tx.m_rulesMessages) std::cout<<"message="<<m.m_rule.m_ruleId<<"|"<<hex(m.m_message)<<"|"<<hex(m.m_data)<<"\n";
 }
}

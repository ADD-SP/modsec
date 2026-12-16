#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
std::string hex(const std::string &s) { const char *d="0123456789abcdef"; std::string o; for(unsigned char c:s){o+=d[c>>4];o+=d[c&15];} return o; }
int main(int argc,char **argv) {
 if(argc!=2)return 2;
 std::ifstream in(argv[1], std::ios::binary); std::ostringstream b; b<<in.rdbuf(); if(!in)return 3;
 modsecurity::ModSecurity e;
 std::cout<<"version="<<e.whoAmI()<<"\nfixture_hex="<<hex(b.str())<<"\n";
 modsecurity::RulesSet r;
 int load=r.load(b.str().c_str()); std::cout<<"LOAD return="<<load<<" error="<<r.getParserError()<<"\n"; if(load<0)return 0;
 for(const char *method:{"GET","POST","GET"}) {
 modsecurity::Transaction t(&e,&r,nullptr);
 std::cout<<"TX method="<<method<<" connection="<<t.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<" uri="<<t.processURI("/fruit",method,"1.1")<<"\n";
 const int phase=t.processRequestHeaders(); std::cout<<"PHASE request_headers="<<phase<<"\n";
 for(const auto &m:t.m_rulesMessages)std::cout<<"EVENT id="<<m.m_rule.m_ruleId<<" message_hex="<<hex(m.m_message)<<" data_hex="<<hex(m.m_data)<<"\n";
 for(const char *name:{"rind","plum","apple","copy"}) {
 auto g=t.m_collections.m_global_collection->resolveFirst(name,t.m_collections.m_global_collection_key,r.m_secWebAppId.m_value);
 auto v=t.m_collections.m_tx_collection->resolveFirst(name);
 std::cout<<"READ GLOBAL."<<name<<" present="<<(g?1:0)<<" hex="<<(g?hex(*g):"")<<" TX."<<name<<" present="<<(v?1:0)<<" hex="<<(v?hex(*v):"")<<"\n";
 }
 }
}

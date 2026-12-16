#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iostream>
#include <iterator>
std::string hex(const std::string &s){const char *h="0123456789abcdef";std::string out;for(unsigned char c:s){out+=h[c>>4];out+=h[c&15];}return out;}
int main(int argc,char**argv){
 if(argc!=2)return 2;
 std::ifstream f(argv[1],std::ios::binary);if(!f)return 3;
 std::string source((std::istreambuf_iterator<char>(f)),std::istreambuf_iterator<char>());
 std::cout<<"READ bytes="<<source.size()<<" hex="<<hex(source)<<'\n';
 modsecurity::ModSecurity engine; std::cerr<<engine.whoAmI()<<'\n';modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 if(loaded<0){std::cout<<"LOAD error "<<rules.getParserError()<<'\n';return 0;}
 std::cout<<"LOAD ok raw="<<loaded<<'\n';
 int i=0; for(const char*method:{"PATCH","GET","PATCH"}){
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
 int u=tx.processURI("/fruit",method,"1.1");int h=tx.processRequestHeaders();
 std::cout<<"TX "<<i++<<" "<<method<<" connection="<<c<<" uri="<<u<<" headers="<<h<<'\n';
 for(const auto&m:tx.m_rulesMessages)std::cout<<"EVENT "<<m.m_rule.m_ruleId<<" "<<hex(m.m_message)<<" "<<hex(m.m_data)<<'\n';
 for(const char*key:{"fruit","copied"}){auto v=tx.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"VALUE "<<key<<" "<<(v?"Some(\""+hex(*v)+"\")":"None")<<'\n';}
 }
}

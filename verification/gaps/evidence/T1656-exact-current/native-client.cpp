#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <string>
int main(int argc,char**argv){
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cout<<"version="<<engine.whoAmI()<<"\n";
 int n=rules.loadFromUri(argv[1]);std::cout<<"load="<<(n<0?"rejected":"accepted")<<"\nload-count="<<n<<"\n";
 if(n<0){std::cout<<"error="<<rules.getParserError()<<"\n";return 0;}
 std::ifstream input(argv[2]);std::string row;
 while(std::getline(input,row)){
 auto tab=row.find('\t');if(tab==std::string::npos)return 2;
 std::cout<<"case="<<row.substr(0,tab)<<"\n";
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"connection="<<tx.processConnection("127.0.0.1",1234,"127.0.0.1",80)<<"\n";
 std::cout<<"uri="<<tx.processURI("/label-check","GET","1.1")<<"\n";
 tx.addRequestHeader("X-Fruit",row.substr(tab+1));
 std::cout<<"p1="<<tx.processRequestHeaders()<<"\n";std::cout<<"p2="<<tx.processRequestBody()<<"\n";
 tx.addResponseHeader("X-Harvest",row.substr(tab+1));
 std::cout<<"p3="<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";std::cout<<"p4="<<tx.processResponseBody()<<"\n";std::cout<<"p5="<<tx.processLogging()<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"message="<<m.m_rule.m_ruleId<<":"<<m.m_message<<"|"<<m.m_data<<"\n";
 for(const char*key:{"trace","label","seed","count","fruit"}){auto v=tx.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"tx="<<key<<":"<<(v?*v:"<absent>")<<"\n";}
 }
}

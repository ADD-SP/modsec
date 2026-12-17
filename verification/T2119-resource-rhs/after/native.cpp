#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <string>
int main(int argc,char**argv) {
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;
 std::cout<<"runtime="<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet rules; int n=rules.loadFromUri(argv[1]);
 std::cout<<"load="<<n<<"\n"; if(n<0){std::cout<<rules.getParserError()<<"\n";return 0;}
 std::ifstream input(argv[2]); std::string method,uri,version; int i=0;
 while(input>>method>>uri>>version){
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 int conn=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
 int u=tx.processURI(uri.c_str(),method.c_str(),version.c_str());
 std::cout<<"tx="<<i<<" method="<<method<<" uri="<<uri<<" version="<<version<<" connection="<<conn<<" processURI="<<u<<"\n";
 for(int phase=1;phase<=5;++phase){
 int r=0; switch(phase){case 1:r=tx.processRequestHeaders();break;case 2:r=tx.processRequestBody();break;case 3:r=tx.processResponseHeaders(200,"HTTP/1.1");break;case 4:r=tx.processResponseBody();break;case 5:r=tx.processLogging();break;}
 std::cout<<"tx="<<i<<" phase="<<phase<<" result="<<r<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"record tx="<<i<<" phase="<<phase<<" id="<<m.m_rule.m_ruleId<<" msg="<<m.m_message<<" data="<<m.m_data<<"\n";
 }++i; }
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <vector>
int main(int argc,char **argv) {
 if(argc<3) return 2;
 std::ifstream input(argv[1]);
 std::vector<std::string> uris;
 for(std::string line;std::getline(input,line);) uris.push_back(line);
 if(!input.eof() || uris.empty()) return 3;
 modsecurity::ModSecurity ms;
 std::cout << "VERSION " << ms.whoAmI() << '\n';
 for(int i=2;i<argc;i++) {
  modsecurity::RulesSet rs;
  int n=rs.loadFromUri(argv[i]);
  std::cout << "CONFIG " << argv[i] << " LOAD " << n << '\n';
  if(n<0) {std::cout << "ERROR " << rs.getParserError() << '\n';continue;}
  for (const auto &uri : uris) {
   modsecurity::Transaction tx(&ms,&rs,nullptr);
   int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080);
   int u=tx.processURI(uri.c_str(),"GET","1.1");
   int h=tx.processRequestHeaders();
   std::cout << "TX "<< uri << " RETURNS "<<c<<','<<u<<','<<h<<'\n';
   for(const auto &m:tx.m_rulesMessages)
    std::cout << "EVENT id="<<m.m_rule.m_ruleId << " severity="<<m.m_severity <<" msg=["<<m.m_message<<"] data=["<<m.m_data<<"]\n";
  }
 }
}

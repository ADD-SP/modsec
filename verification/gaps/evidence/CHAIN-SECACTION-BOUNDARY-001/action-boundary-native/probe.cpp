#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/transaction.h>
static std::string read(const char* p) { std::ifstream f(p); std::ostringstream s; s<<f.rdbuf(); return s.str(); }
static void snapshot(modsecurity::Transaction& t, const char* stage) {
 std::cout<<" snapshot="<<stage<<" count="<<t.m_rulesMessages.size()<<'\n';
 for(const auto& m:t.m_rulesMessages) std::cout<<" message id="<<m.m_rule.m_ruleId<<" msg=["<<m.m_message<<"] data=["<<m.m_data<<"]\n";
}
int main(int argc,char** argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rs;
 std::cout<<"version="<<ms.whoAmI()<<" mode="<<argv[1]<<" path="<<argv[2]<<'\n';
 auto text=read(argv[2]); int result=0;
 if(std::string(argv[1])=="file") result=rs.loadFromUri(argv[2]);
 else if(std::string(argv[1])=="text") result=rs.load(text.c_str(),argv[2]);
 else { std::istringstream lines(text); std::string line; while(std::getline(lines,line)) { result=rs.load((line+"\n").c_str(),argv[2]); std::cout<<" separate_load="<<result<<" line=["<<line<<"]\n"; if(result<0) break; } }
 std::cout<<"load="<<result<<" error=["<<rs.getParserError()<<"]\n";
 if(result<0) return 0;
 for(int p=0;p<8;p++) for(const auto& r:rs.m_rulesSetPhases.at(p)->m_rules) {
  auto a=std::dynamic_pointer_cast<modsecurity::RuleWithActions>(r); int n=0;
  for(auto q=a;q;q=q->m_chainedRuleChild) n++;
  std::cout<<"group phase="<<p<<" id="<<(a?a->m_ruleId:0)<<" members="<<n<<'\n';
 }
 const char* methods[]={"PATCH","PATCH","GET","PATCH","PATCH","PATCH"};
 const char* fruits[]={"pear","plum","pear","pear","pear","pear"};
 const char* children[]={"QUINCE","QUINCE","QUINCE","plum","QUINCE","QUINCE"};
 const char* uris[]={"/fruit?fruit=pear","/fruit?fruit=pear","/fruit?fruit=pear","/fruit?fruit=pear","/fruit?fruit=plum","/fruit?fruit=pear"};
 for(int i=0;i<6;i++) { modsecurity::Transaction tx(&ms,&rs,nullptr);
  std::cout<<"tx="<<i<<" method="<<methods[i]<<" fruit="<<fruits[i]<<" child="<<children[i]<<" uri="<<uris[i]<<'\n';
  std::cout<<" connection="<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<'\n';
  std::cout<<" uri="<<tx.processURI(uris[i],methods[i],"1.1")<<'\n';
  std::cout<<" header_host="<<tx.addRequestHeader("Host","localhost")<<" header_fruit="<<tx.addRequestHeader("X-Fruit1",fruits[i])<<" header_child="<<tx.addRequestHeader("X-Child",children[i])<<'\n';
  std::cout<<" phase1="<<tx.processRequestHeaders()<<'\n'; snapshot(tx,"phase1");
  std::cout<<" phase2="<<tx.processRequestBody()<<'\n'; snapshot(tx,"phase2");
 }
}

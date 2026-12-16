#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/transaction.h>
#include <modsecurity/collection/collection.h>
static std::string read(const char* p) { std::ifstream f(p); std::ostringstream s; s<<f.rdbuf(); return s.str(); }
static void snapshot(modsecurity::Transaction& t, const char* stage) {
 std::cout<<"snapshot "<<stage<<" messages="<<t.m_rulesMessages.size()<<'\n';
 int n=0; for(const auto& m:t.m_rulesMessages) std::cout<<"message "<<n++<<" id="<<m.m_rule.m_ruleId<<" line="<<m.m_rule.getLineNumber()<<" msg=["<<m.m_message<<"] data=["<<m.m_data<<"]\n";
 for(const auto* key:{"fruit","child","action","child_saw","copy","middle","second","saved","later"}) {
  auto v=t.m_collections.m_tx_collection->resolveFirst(key);
  std::cout<<"tx "<<key<<" present="<<(v?1:0)<<" value=["<<(v?*v:"")<<"]\n";
 }
}
int main(int argc,char** argv) {
 if(argc!=4) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rs;
 std::cout<<"version="<<ms.whoAmI()<<" mode="<<argv[1]<<" config="<<argv[2]<<" inputs="<<argv[3]<<'\n';
 auto text=read(argv[2]); int result=std::string(argv[1])=="file"?rs.loadFromUri(argv[2]):rs.load(text.c_str(),argv[2]);
 std::cout<<"load="<<result<<" error=["<<rs.getParserError()<<"]\n";
 if(result<0) return 0;
 for(int p=0;p<8;p++) for(const auto& r:rs.m_rulesSetPhases.at(p)->m_rules) {
  auto a=std::dynamic_pointer_cast<modsecurity::RuleWithActions>(r); int n=0;
  for(auto q=a;q;q=q->m_chainedRuleChild) n++;
  std::cout<<"group slot="<<p<<" declared_phase="<<(a?a->getPhase()-1:-1)<<" id="<<(a?a->m_ruleId:0)<<" members="<<n<<" line="<<r->getLineNumber()<<'\n';
  for(auto q=a;q;q=q->m_chainedRuleChild) std::cout<<"member id="<<q->m_ruleId<<" line="<<q->getLineNumber()<<" chained="<<q->isChained()<<'\n';
 }
 std::ifstream inputs(argv[3]); std::string line; int i=0;
 while(std::getline(inputs,line)) {
  std::istringstream in(line); std::vector<std::string> v; std::string val; while(std::getline(in,val,'\t')) v.push_back(val); if(v.size()!=5) return 3;
  modsecurity::Transaction tx(&ms,&rs,nullptr); std::cout<<"transaction "<<i++<<" name="<<v[0]<<" method="<<v[1]<<" uri="<<v[2]<<" orchard="<<v[3]<<" fruit1="<<v[4]<<'\n';
  std::cout<<"host connection="<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<'\n';
  std::cout<<"host uri="<<tx.processURI(v[2].c_str(),v[1].c_str(),"1.1")<<'\n';
  if(v[3]!="-") std::cout<<"host orchard="<<tx.addRequestHeader("X-Orchard",v[3])<<'\n';
  if(v[4]!="-") std::cout<<"host fruit1="<<tx.addRequestHeader("X-Fruit1",v[4])<<'\n';
  std::cout<<"host request_headers="<<tx.processRequestHeaders()<<'\n'; snapshot(tx,"phase1");
  std::cout<<"host request_body="<<tx.processRequestBody()<<'\n'; snapshot(tx,"phase2");
  std::cout<<"host response_headers="<<tx.processResponseHeaders(200,"HTTP/1.1")<<'\n';
  std::cout<<"host response_body="<<tx.processResponseBody()<<'\n';
  std::cout<<"host logging="<<tx.processLogging()<<'\n'; snapshot(tx,"phase5");
 }
}

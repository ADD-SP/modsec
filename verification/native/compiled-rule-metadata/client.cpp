#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
static void records(const modsecurity::Transaction& tx, int n, const char* stage) {
 std::cout << "TX " << n << " " << stage << " count=" << tx.m_rulesMessages.size() << "\n";
 for (const auto& r : tx.m_rulesMessages) {
  const auto& q=r.m_rule;
  std::cout << "REC id="<<q.m_ruleId<<" phase="<<r.getPhase()<<" msg="<<std::quoted(r.m_message)
   <<" data="<<std::quoted(r.m_data)<<" record_severity="<<r.m_severity
   <<" rule_has_severity="<<q.hasSeverity();
  if(q.hasSeverity()) std::cout<<" rule_severity="<<q.severity();
  std::cout<<" maturity="<<q.m_maturity<<" accuracy="<<q.m_accuracy<<" rev="<<std::quoted(q.m_rev)
   <<" ver="<<std::quoted(q.m_ver)<<" tags=";
  for(const auto& t:r.m_tags) std::cout<<std::quoted(t)<<",";
  std::cout<<"\n";
 }
}
int main(int argc,char** argv) {
 if(argc!=2) return 2;
 modsecurity::ModSecurity ms;
 std::cout<<"VERSION "<<ms.whoAmI()<<"\n";
 modsecurity::RulesSet rs;
 int load=rs.loadFromUri(argv[1]);
 std::cout<<"LOAD "<<load<<" ERROR "<<std::quoted(rs.getParserError())<<"\n";
 if(load<0) return 0;
 for(int n=1;n<=2;n++) {
  modsecurity::Transaction tx(&ms,&rs,nullptr);
  records(tx,n,"fresh");
  std::cout<<"URI "<<tx.processURI("/apple","GET","1.1")<<"\n";
  int headers=tx.processRequestHeaders();
  std::cout<<"HEADERS "<<headers<<"\n";
  records(tx,n,"headers");
  int body=tx.processRequestBody();
  std::cout<<"BODY "<<body<<"\n";
  records(tx,n,"body");
 }
}

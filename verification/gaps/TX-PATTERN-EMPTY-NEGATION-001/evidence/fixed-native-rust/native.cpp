#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <cstdlib>
static void callback(void*,const void* p){ const auto &m=*static_cast<const modsecurity::RuleMessage*>(p); std::cout<<"callback id="<<m.m_rule.m_ruleId<<" tx="<<m.m_transaction.m_id<<" phase="<<m.getPhase()<<" text="<<m.m_message<<"\n"; }
static void result(modsecurity::Transaction &tx,const char* phase){ modsecurity::ModSecurityIntervention i{}; const bool r=tx.intervention(&i); std::cout<<"intervention phase="<<phase<<" present="<<r<<" status="<<i.status<<" disruptive="<<i.disruptive<<"\n"; free(i.url); free(i.log); }
int main() {
 modsecurity::ModSecurity engine; std::cout << "version=" << engine.whoAmI() << "\n";
 engine.setServerLogCb(callback,modsecurity::RuleMessageLogProperty);
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri("/workspace/verification/crs_offline/fixed-startup-profile.conf");
 std::cout << "load=" << loaded << "\n"; if(loaded<0)return 2;
 modsecurity::Transaction tx(&engine,&rules,"ordinary-form",nullptr);
 std::cout<<"connection="<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
 std::cout<<"uri="<<tx.processURI("/","POST","1.1")<<"\n";
 tx.addRequestHeader("User-Agent","OWASP CRS test agent");
 tx.addRequestHeader("Host","localhost");
 tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
 tx.addRequestHeader("Accept","text/xml,application/xml,application/xhtml+xml,text/html;q=0.9,text/plain;q=0.8,image/png,*/*;q=0.5");
 std::cout<<"request_headers="<<tx.processRequestHeaders()<<"\n";
 result(tx,"request_headers");
 const unsigned char body[]="test=value";
 std::cout<<"append="<<tx.appendRequestBody(body,10)<<"\n";
 std::cout<<"request_body="<<tx.processRequestBody()<<"\n";
 result(tx,"request_body");
 std::vector<const modsecurity::VariableValue*> values;
 tx.m_variableArgsPost.resolve(&values);
 for(auto v:values)std::cout<<"form="<<v->getKey()<<"="<<v->getValue()<<"\n";
 std::cout<<"logging="<<tx.processLogging()<<"\n";
 bool expected=true;
 for(const auto &m:tx.m_rulesMessages){std::cout<<"message id="<<m.m_rule.m_ruleId<<" tx="<<m.m_transaction.m_id<<" phase="<<m.getPhase()<<" text="<<m.m_message<<"\n";if(m.m_rule.m_ruleId==920420)expected=false;}
 std::cout<<"expected_no_920420="<<expected<<"\n";
}

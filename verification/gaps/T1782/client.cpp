#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <iostream>
#include <iomanip>
static void emit(const char *kind,const modsecurity::RuleMessage &r) {
 std::cout << kind << " id=" << r.m_rule.m_ruleId << " phase=" << r.getPhase() << " msg=" << std::quoted(r.m_message) << " data=" << std::quoted(r.m_data) << '\n';
}
static void cb(void*,const void *v) { emit("callback",*static_cast<const modsecurity::RuleMessage*>(v)); }
int main(int argc,char **argv) {
 if(argc!=2)return 2;
 modsecurity::ModSecurity ms;
 std::cout << "version=" << ms.whoAmI() << '\n';
 ms.setServerLogCb(cb,modsecurity::RuleMessageLogProperty);
 modsecurity::RulesSet rules;
 int rc=rules.loadFromUri(argv[1]);
 std::cout << "load=" << rc << " error=" << std::quoted(rules.m_parserError.str()) << '\n';
 if(rc<0)return 0;
 for (int n=0;n<2;n++) {
 modsecurity::Transaction tx(&ms,&rules,nullptr);
 std::cout << "transaction=" << n << '\n';
 auto snap=[&](const char* stage,int result){std::cout << "stage=" <<stage<<" rc="<<result<<" retained="<<tx.m_rulesMessages.size()<<'\n';for(const auto&r:tx.m_rulesMessages)emit("retained",r);};
 snap("connection",tx.processConnection("127.0.0.1",12345,"127.0.0.1",80));
 snap("uri",tx.processURI(n==0?"/apple":"/pear","GET","1.1"));
 tx.addRequestHeader("Host","fruit.invalid");
 snap("request_headers",tx.processRequestHeaders());
 snap("request_body",tx.processRequestBody());
 snap("response_headers",tx.processResponseHeaders(200,"HTTP/1.1"));
 snap("response_body",tx.processResponseBody());
 snap("logging",tx.processLogging());
 }
}

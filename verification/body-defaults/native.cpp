#include <iostream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
int main() {
 modsecurity::ModSecurity engine;
 std::cout << "version=" << engine.whoAmI() << '\n';
 for (std::string mode : {"On", "DetectionOnly", "Off"}) {
  for (std::string action : {"", "Reject", "ProcessPartial"}) {
   for (bool nofiles : {false, true}) {
    std::string config = "SecRuleEngine " + mode + "\nSecRequestBodyAccess On\nSecRequestBodyLimit " + (nofiles ? "64" : "4") + "\nSecRequestBodyNoFilesLimit " + (nofiles ? "4" : "64") + "\n";
    if (!action.empty()) config += "SecRequestBodyLimitAction " + action + "\n";
    config += "SecRule INBOUND_DATA_ERROR \"@streq 1\" \"id:281501,phase:2,pass,log,msg:'size flag'\"\n";
    modsecurity::RulesSet rules;
    int loaded = rules.load(config.c_str());
    if (loaded < 0) { std::cerr << rules.getParserError(); return 2; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processURI("/", "POST", "HTTP/1.1");
    tx.addRequestHeader("Content-Type", "application/x-www-form-urlencoded");
    int headers=tx.processRequestHeaders();
    auto intervention=[&]() {modsecurity::ModSecurityIntervention i{}; bool yes=tx.intervention(&i); return yes?i.status:0;};
    const std::string body="a=pear";
    int append=tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
    int ai=intervention();
    int phase=tx.processRequestBody();
    int pi=intervention();
    std::cout << mode << "/" << (action.empty()?"omitted":action) << "/" << (nofiles?"nofiles":"total") << " load=" << loaded << " headers=" << headers << " append=" << append << " append_status=" << ai << " phase=" << phase << " phase_status=" << pi << " body=" << tx.m_requestBody.str() << " messages=" << tx.m_rulesMessages.size() << '\n';
   }
  }
 }
}

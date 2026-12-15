#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>

int main() {
 modsecurity::ModSecurity engine;
 std::cout << "runtime=" << engine.whoAmI() << '\n';
 for (const std::string spelling : {"RULE.rev", "RULE:rev", "RULE.REV", "rule.rev"}) {
  for (const std::string rev : {"", "7", "007", "Pear"}) {
   std::string rules = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq GET\" \"id:41001,phase:1,pass,nolog,rev:'91',setvar:'tx.previous=%{RULE.rev}'\"\n";
   rules += "SecRule REQUEST_METHOD \"@streq GET\" \"id:41002,phase:1,pass,nolog,";
   if (!rev.empty()) rules += "rev:'"+rev+"',";
   rules += "setvar:'tx.value=%{"+spelling+"}',setvar:'tx.wrapped=L%{"+spelling+"}R',setvar:'tx.control=%{RULE.id}'\"\n";
   rules += "SecRule TX:wrapped \"@rx ^\" \"id:41003,phase:1,pass,log,msg:'apple',logdata:'wrapped=[%{TX.wrapped}] value=[%{TX.value}] control=[%{TX.control}] previous=[%{TX.previous}]'\"\n";
   rules += "SecRule TX:control \"@streq 41002\" \"id:41004,phase:1,pass,log,msg:'banana'\"\n";
   for (const auto &pair : {std::pair<std::string,std::string>{"LR","cherry"},{"L7R","date"},{"L007R","fig"},{"LPearR","grape"},{"L91R","kiwi"}}) {
    static_cast<void>(pair);
    rules += "SecRule TX:wrapped \"@streq "+pair.first+"\" \"id:" + std::to_string(41010 + (pair.second == "cherry" ? 0 : pair.second == "date" ? 1 : pair.second == "fig" ? 2 : pair.second == "grape" ? 3 : 4)) + ",phase:1,pass,log,msg:'"+pair.second+"'\"\n";
   }
   rules += "SecRule &TX:value \"@eq 1\" \"id:41020,phase:1,pass,log,msg:'lemon'\"\n";
   rules += "SecRule &TX:value \"@eq 0\" \"id:41021,phase:1,pass,log,msg:'mango'\"\n";
   modsecurity::RulesSet rs;
   int load = rs.load(rules.c_str());
   std::cout << "CASE spelling="<<spelling<<" rev="<<(rev.empty()?"ABSENT":rev)<<"\nRULES\n"<<rules<<"LOAD="<<load<<" error="<<rs.getParserError()<<'\n';
   if (load < 0) continue;
   for (const char* method : {"GET", "POST", "GET"}) {
    modsecurity::Transaction tx(&engine, &rs, nullptr);
    int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
    int u=tx.processURI("/fruit",method,"1.1");
    tx.addRequestHeader("Host","fruit.invalid");
    int h=tx.processRequestHeaders();
    std::cout<<"TX="<<method<<" connection="<<c<<" uri="<<u<<" headers="<<h<<" messages="<<tx.m_rulesMessages.size()<<'\n';
    for (const auto& rm : tx.m_rulesMessages) std::cout<<"message="<<rm.m_message<<" data="<<rm.m_data<<'\n';
   }
  }
 }
}

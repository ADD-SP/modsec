#include <iostream>
#include <string>
#include <vector>
#include <modsecurity/intervention.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
int run(const std::string &rule, const std::vector<std::string>& values) {
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::string src="SecRuleEngine On\n"+rule+"\n";
 if (rules.load(src.c_str()) < 0) { std::cerr<<rules.getParserError()<<"\n"; return -1; }
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 tx.processConnection("127.0.0.1",1234,"127.0.0.1",80); tx.processURI("/","GET","1.1");
 for (auto &v: values) tx.addRequestHeader(rule.find("X-Probe") != std::string::npos ? "X-Probe" : "X",v.c_str());
 tx.processRequestHeaders(); modsecurity::ModSecurityIntervention i; modsecurity::intervention::clean(&i);
 bool denied=tx.intervention(&i); int status=denied?i.status:0; modsecurity::intervention::clean(&i); return status;
}
int main(){
 std::vector<std::pair<std::string,std::vector<std::string>>> cases={
 {"SecRule REQUEST_HEADERS:X-Probe \"!@rx hit\" \"id:8104,phase:1,pass,setvar:TX.expected=1\"\nSecRule TX:expected \"@streq 1\" \"id:8105,phase:1,deny,status:403\"",{"hit","miss"}},
 {"SecRule REQUEST_HEADERS:X-Probe \"!@rx hit\" \"id:8104,phase:1,pass,setvar:TX.expected=1\"\nSecRule TX:expected \"@streq 1\" \"id:8105,phase:1,deny,status:403\"",{"hit","hit again"}},
 {"SecRule REQUEST_HEADERS:X-Probe \"!@rx hit\" \"id:8104,phase:1,pass,setvar:TX.expected=1\"\nSecRule TX:expected \"@streq 1\" \"id:8105,phase:1,deny,status:403\"",{"miss","still-miss"}},
 {"SecRule REQUEST_HEADERS:X \"!@rx foo\" \"id:79,phase:1,deny,status:403\"",{"foo","bar"}},
 {"SecRule REQUEST_HEADERS:X \"!@contains foo\" \"id:79,phase:1,deny,status:403\"",{"foo","bar"}},
 {"SecRule REQUEST_HEADERS:X \"!@rx foo\" \"id:79,phase:1,deny,status:403\"",{"foo","food"}},
 {"SecRule REQUEST_HEADERS:X \"!@rx foo\" \"id:79,phase:1,deny,status:403\"",{"bar","baz"}},
 };
 for(auto &c:cases){ int s=run(c.first,c.second); std::cout<<c.first<<" values="; for(auto &v:c.second) std::cout<<v<<","; std::cout<<" status="<<s<<"\n"; }
 std::cout<<"absent !@rx foo status="<<run("SecRule REQUEST_HEADERS:X \"!@rx foo\" \"id:79,phase:1,deny,status:403\"",{})<<"\n";
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <fstream>
#include <iostream>
using namespace modsecurity;
int main(int argc,char**argv){ ModSecurity ms; ms.setConnectorInformation("capture-probe/1"); const bool explicitChild=argc>1;
 std::string rules="SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Starter \"@rx ^(apple)$\" \"id:9901,phase:1,pass,capture,chain\"\nSecRule TX:1 \"@streq apple\" \"chain\"\nSecRule REQUEST_HEADERS:X-Child \"@rx ^(plum)$\" \"setvar:TX.child=%{TX.1}" + std::string(explicitChild?",capture":"") + "\"\nSecRule TX:child \"@streq plum\" \"id:9902,phase:1,deny,status:451\"\n";
 std::ofstream f("/tmp/capture-probe.conf"); f<<rules; f.close(); RulesSet rs; std::cout<<"load="<<rs.loadFromUri("/tmp/capture-probe.conf")<<"\n";
 for(const auto& c: {std::pair{"apple","plum"}, {"plum","plum"}, {"apple","apple"}, {"apple","pear"}}){Transaction tx(&ms,&rs,nullptr); tx.processURI("/","GET","1.1"); tx.addRequestHeader("X-Starter",c.first);tx.addRequestHeader("X-Child",c.second);int rc=tx.processRequestHeaders();ModSecurityIntervention i{};bool has=tx.intervention(&i);std::cout<<c.first<<"/"<<c.second<<" rc="<<rc<<" intervention="<<has<<" status="<<i.status<<"\n";}
}

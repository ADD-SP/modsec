// Offline synthetic capture side effects; no personal/payment identifiers.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
int main() {
 modsecurity::ModSecurity engine; bool okay=true;
 std::cout << engine.whoAmI() << '\n';
 for (auto op : {"verifyCC", "verifySSN", "verifyCPF", "verifySVNR"}) {
  std::string positive=std::string(op)=="verifyCC"?"18":std::string(op)=="verifySSN"?"123-45-6788":std::string(op)=="verifyCPF"?"00000000191":"0006000001";
  for (auto input : {positive, std::string("garden")}) {
   for (auto capture : {false,true}) {
    std::string source="SecRuleEngine On\nSecAction \"id:278610,phase:1,pass,setvar:tx.0=seed,setvar:tx.1=keep\"\nSecRule REQUEST_METHOD \"!@"+std::string(op)+" ^.*$\" \"id:278611,phase:1,pass,t:trim,setvar:tx.action=ran"+(capture?std::string(",capture"):std::string())+"\"\nSecRule TX:0 \"@streq "+positive+"\" \"id:278612,phase:1,deny,status:411\"\nSecRule TX:action \"@streq ran\" \"id:278613,phase:1,deny,status:412\"\nSecRule TX:0 \"@streq seed\" \"id:278614,phase:1,deny,status:413\"\n";
    modsecurity::RulesSet rules; int load=rules.load(source.c_str());
    if(load<0){std::cerr<<rules.getParserError();return 1;}
    modsecurity::Transaction tx(&engine,&rules,nullptr); std::string method=" "+input+" ";
    int uri=tx.processURI("/example",method.c_str(),"1.1"); int rc=tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention iv{};iv.status=200;tx.intervention(&iv);
    int expected=input==positive?(capture?411:413):412;
    std::cout<<op<<'\t'<<input<<'\t'<<capture<<'\t'<<load<<'\t'<<uri<<'\t'<<rc<<'\t'<<iv.status<<'\t'<<expected<<'\n';
    okay &= iv.status==expected; free(iv.url);free(iv.log);
   }
  }
 }
 return okay?0:1;
}

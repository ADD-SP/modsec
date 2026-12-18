// Offline public-API checksum-family observations; synthetic fixtures only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
#include <vector>
struct Case { std::string name, op, input; int expected; };
int main() {
 modsecurity::ModSecurity engine;
 std::cout << "version\t" << engine.whoAmI() << '\n';
 bool okay=true;
 for (const auto &op : {"verifySSN", "verifyCPF", "verifySVNR"}) {
  for (const auto &pattern : {"", " ", " (", " .*"}) {
   modsecurity::RulesSet rules;
   std::string source="SecRule REQUEST_METHOD \"@"+std::string(op)+pattern+"\" \"id:278600,phase:1,pass\"\n";
   int load=rules.load(source.c_str());
   std::cout << "admission\t" << op << '\t' << pattern << '\t' << load << '\n';
   if(load<0) std::cerr << rules.getParserError() << '\n';
  }
 }
 const std::vector<Case> cases={
 {"ssn-positive", "@verifySSN .*", "123-45-6788",409},
 {"ssn-sequential", "@verifySSN .*", "123456789",200},
 {"ssn-area", "@verifySSN .*", "740-12-3456",200},
 {"ssn-extra", "@verifySSN ^.*$", "123-45-67880",409},
 {"ssn-suffix-anchor", "@verifySSN ^[0-9-]+$", "x123-45-6788",409},
 {"ssn-reverse", "@verifySSN [0-9-]{11}", "123-45-6788 123-45-6787",409},
 {"cpf-positive", "@verifyCPF .*", "00000000191",409},
 {"cpf-negative", "@verifyCPF .*", "00000000192",200},
 {"cpf-repeated", "@verifyCPF .*", "00000000000",200},
 {"cpf-extra", "@verifyCPF ^.*$", "000000001919",409},
 {"svnr-positive", "@verifySVNR .*", "0006000001",409},
 {"svnr-negative", "@verifySVNR .*", "0005000001",200},
 {"svnr-repeated-eight", "@verifySVNR ^.*$", "8888888888",409},
 {"svnr-repeated-nine", "@verifySVNR ^.*$", "9999999999",409},
 {"svnr-repeated", "@verifySVNR .*", "0000000000",200},
 {"svnr-extra", "@verifySVNR ^.*$", "00060000019",409},
 {"empty", "@verifyCPF .*", "",200},
 {"case-negation", "!@VeRiFyCpF .*", "garden",409},
 };
 for(const auto &c: cases) {
  modsecurity::RulesSet rules;
  std::string source="SecRuleEngine On\nSecRule REQUEST_METHOD \""+c.op+"\" \"id:278601,phase:1,deny,status:409,capture\"\n";
  int load=rules.load(source.c_str());
  if(load<0) {std::cerr<<rules.getParserError(); okay=false; continue;}
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  int uri=tx.processURI("/example",c.input.c_str(),"1.1");
  int rc=tx.processRequestHeaders();
  modsecurity::ModSecurityIntervention iv{}; iv.status=200;
  bool intervention=tx.intervention(&iv);
  std::cout<<c.name<<'\t'<<c.op<<'\t'<<c.input<<'\t'<<load<<'\t'<<uri<<'\t'<<rc<<'\t'<<intervention<<'\t'<<iv.status<<'\n';
  okay &= iv.status==c.expected;
  free(iv.url); free(iv.log);
 }
 for (const auto &c : std::vector<Case>{
  {"reverse", "@verifyCPF [0-9]{11}", "00000000191 00000000272",411},
  {"group", "@verifyCPF (00000000191)x", "00000000191x",411},
  {"suffix-capture", "@verifySSN ^.*$", "123-45-67880",411},
  {"trim-capture", "@verifySVNR (.*)", " 0006000001 ",411},
 }) {
  std::string expected = c.name=="reverse" ? "00000000272" : c.name=="group" ? "00000000191" : c.name=="suffix-capture" ? "23-45-67880" : "0006000001";
  std::string source="SecRuleEngine On\nSecRule REQUEST_METHOD \""+c.op+"\" \"id:278605,phase:1,pass,capture,t:trim\"\n"
   "SecRule TX:1 \"@rx .\" \"id:278607,phase:1,deny,status:412\"\n"
   "SecRule TX:0 \"@streq "+expected+"\" \"id:278606,phase:1,deny,status:411\"\n";
  modsecurity::RulesSet rules; int load=rules.load(source.c_str());
  if(load<0) { okay=false; continue; }
  modsecurity::Transaction tx(&engine,&rules,nullptr); tx.processURI("/example",c.input.c_str(),"1.1");
  int rc=tx.processRequestHeaders(); modsecurity::ModSecurityIntervention iv{}; iv.status=200; tx.intervention(&iv);
  std::cout<<"capture-"<<c.name<<'\t'<<c.op<<'\t'<<c.input<<'\t'<<expected<<'\t'<<load<<'\t'<<rc<<'\t'<<iv.status<<'\n';
  okay &= iv.status==c.expected; free(iv.url); free(iv.log);
 }
 std::cout<<"checks\t"<<(okay?"passed":"failed")<<'\n';
 return okay?0:1;
}

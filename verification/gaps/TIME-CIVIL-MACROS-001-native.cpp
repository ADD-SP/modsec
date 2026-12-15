#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>

int main() {
  modsecurity::ModSecurity engine;
  for (const auto &test : {std::string("hour-gt"), std::string("hour-lt"), std::string("assigned")}) {
    modsecurity::RulesSet rules;
    std::string source = "SecRuleEngine On\n";
    if (test == "hour-gt") source += "SecRule TIME_HOUR \"@gt 0\" \"id:1901,phase:1,deny,status:403\"\n";
    else if (test == "hour-lt") source += "SecRule TIME_HOUR \"@lt 24\" \"id:1902,phase:1,deny,status:403\"\n";
    else source += "SecRule TIME_MON \"@rx ^[1-9][0-2]?$\" \"id:1903,phase:1,pass,nolog,setvar:tx:fruit=%{TIME_MON}\"\nSecRule TX:fruit \"@rx ^[1-9][0-2]?$\" \"id:1904,phase:1,deny,status:418\"\nSecRule TIME_EPOCH \"@rx ^[0-9]+$\" \"id:1905,phase:1,pass,nolog\"\n";
    int loaded = rules.load(source.c_str(), "civil-time-probe");
    std::cout << test << " load=" << loaded;
    if (loaded < 0) { std::cout << " error=" << rules.getParserError() << "\n"; continue; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
    tx.processURI("/fruit", "GET", "1.1");
    int rc=tx.processRequestHeaders(); modsecurity::ModSecurityIntervention in{};
    bool hit=tx.intervention(&in);
    std::cout << " headers=" << rc << " intervention=" << hit << " status=" << (hit?in.status:0) << "\n";
  }
  modsecurity::RulesSet invalid;
  const int loaded = invalid.load("SecRuleEngine On\nSecRule TIME_NOT_A_REAL_COMPONENT \"@rx .\" \"id:1906,phase:1,deny\"\n", "civil-time-invalid");
  std::cout << "invalid load=" << loaded << " error=" << invalid.getParserError() << "\n";
  return loaded < 0 ? 0 : 1;
}

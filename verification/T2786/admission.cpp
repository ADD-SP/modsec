// Offline load-only observations. No transaction executes an invalid pattern.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
int main() {
 modsecurity::ModSecurity engine;
 std::cout << engine.whoAmI() << '\n';
 bool okay = true;
 for (const auto &op : {"verifySSN", "verifyCPF", "verifySVNR", "verifyCC", "rx"}) {
  for (const auto &pattern : {"", " ", " (", " [", " (?", " *", " garden"}) {
   const std::string source = "SecRule REQUEST_METHOD \"@" + std::string(op) + pattern + "\" \"id:278609,phase:1,pass\"\n";
   modsecurity::RulesSet rules;
   const int loaded = rules.load(source.c_str());
   std::cout << "source\t" << source << "result\t" << loaded << "\terror\t" << rules.getParserError() << '\n';
   const bool ordinary = std::string(op) == "rx" || std::string(op) == "verifyCC";
   const bool missing = std::string(pattern).empty() || std::string(pattern) == " ";
   const bool malformed = !missing && std::string(pattern) != " garden";
   const bool accept = !missing && (!ordinary || !malformed);
   okay &= (loaded >= 0) == accept;
  }
 }
 return okay ? 0 : 1;
}

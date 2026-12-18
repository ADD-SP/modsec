#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
#include <fstream>
#include <sstream>
int main(int argc, char **argv) {
 modsecurity::ModSecurity engine;
 std::cout << engine.whoAmI() << "\n";
 if (argc == 2) {
  std::ifstream input(argv[1]);
  if (!input) return 2;
  std::ostringstream source;
  source << input.rdbuf();
  modsecurity::RulesSet rules;
  int loaded = rules.load(source.str().c_str());
  std::cout << "fixture load=" << loaded << "\n";
  return loaded < 0 ? 1 : 0;
 }
 for (auto initial : {"On", "Off"}) for (auto control : {"On", "Off", "on", "OFF", "true", "false", "Maybe", ""}) {
  modsecurity::RulesSet rules;
  std::string source = "SecRuleEngine On\nSecAuditEngine Off\nSecRequestBodyAccess " + std::string(initial) + "\nSecRule REQUEST_METHOD \"@streq POST\" \"id:296701,phase:1,pass,nolog,ctl:requestBodyAccess=" + control + "\"\nSecAction \"id:296702,phase:2,pass,log,msg:'body-phase'\"\n";
  int loaded = rules.load(source.c_str());
  std::cout << initial << "/" << control << " load=" << loaded;
  if (loaded < 0) {std::cout << " rejected\n"; continue;}
  for (auto method : {"GET", "POST", "GET"}) {
   modsecurity::Transaction tx(&engine, &rules, nullptr);
   tx.processURI("/fruit", method, "1.1");
   auto h=tx.processRequestHeaders();
   const unsigned char body[] = "pear";
   auto a=tx.appendRequestBody(body,4);
   auto b=tx.processRequestBody();
   std::cout << " " << method << ":" << h << "," << a << "," << b << ",msgs=" << tx.m_rulesMessages.size();
  }
  std::cout << "\n";
 }
}

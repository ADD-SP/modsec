#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/debug_log.h>
#include <iostream>
#include <string>
int main() {
 modsecurity::ModSecurity engine;
 std::cout << "version=" << engine.whoAmI() << '\n';
 const std::string rule="SecRule REQUEST_METHOD \"@streq GET\" \"id:261101,phase:1,pass,log,msg:'apple'\"\n";
 for (const std::string ending : {"", "\n", "\r\n"}) {
  modsecurity::RulesSet r;
  auto a=r.load(("SecDebugLogLevel 9"+ending).c_str());
  auto b=r.load(rule.c_str());
  std::cout << "step ending=" << ending.size() << " accepted=" << (a>=0 && b>=0) << " level=" << r.m_debugLog->getDebugLogLevel() << " rules=" << b << '\n';
 }
 for (int level=0;level<=9;++level) {
  modsecurity::RulesSet r;
  auto a=r.load(("SecDebugLogLevel "+std::to_string(level)+"\n"+rule).c_str());
  std::cout << "combined level=" << level << " accepted=" << (a>=0) << " retained=" << r.m_debugLog->getDebugLogLevel() << '\n';
 }
 for (const char *value : {"-1","10","apple"}) {
  modsecurity::RulesSet r;
  std::cout << "error-control=" << value << " rejected=" << (r.load((std::string("SecDebugLogLevel ")+value+"\n").c_str())<0) << " retained=" << r.m_debugLog->getDebugLogLevel() << '\n';
 }
}

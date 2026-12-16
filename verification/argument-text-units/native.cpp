#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
static std::string read(const char* p) { std::ifstream f(p); std::ostringstream s; s << f.rdbuf(); return s.str(); }
static void run(modsecurity::ModSecurity& ms, modsecurity::RulesSet& rules, const char* uri) {
  modsecurity::Transaction tx(&ms, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI(uri, "GET", "1.1");
  tx.addRequestHeader("Host", "localhost");
  tx.processRequestHeaders();
  std::cout << "uri=" << uri << " phase1_messages=" << msc_get_rules_messages_size(&tx) << "\n";
  std::cout << "\n";
}
int main(int argc, char** argv) {
  if (argc != 2) return 2;
  const std::string dir = argv[1];
  modsecurity::RulesSet rules;
  const auto a = rules.load(read((dir + "/mode.conf").c_str()).c_str(), "mode.conf");
  const auto b = rules.load(read((dir + "/pear.conf").c_str()).c_str(), "pear.conf");
  const auto c = rules.load(read((dir + "/miss.conf").c_str()).c_str(), "miss.conf");
  std::cout << "loads=" << a << ',' << b << ',' << c << "\n";
  if (a < 0 || b < 0 || c < 0) { std::cerr << rules.getParserError() << '\n'; return 1; }
  modsecurity::ModSecurity ms;
  run(ms, rules, "/fruit?fruit=%20PEAR%20");
  run(ms, rules, "/fruit?fruit=plum");
}

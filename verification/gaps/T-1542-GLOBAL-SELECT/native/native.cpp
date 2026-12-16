#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
std::string hex(const std::string &s) {
 std::ostringstream out;
 for (unsigned char c : s) out << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
 return out.str();
}
int main(int argc, char **argv) {
 if (argc != 3) {std::cerr << "usage: native rules.conf methods.txt\n"; return 2;}
 modsecurity::ModSecurity ms;
 std::cout << "VERSION " << ms.whoAmI() << '\n';
 modsecurity::RulesSet rules;
 int loaded = rules.loadFromUri(argv[1]);
 std::cout << "LOAD " << loaded << " ERROR " << rules.getParserError() << '\n';
 if (loaded < 0) return 0;
 std::ifstream input(argv[2]); std::string method; size_t index = 0;
 while (std::getline(input, method)) {
  if (method.empty()) continue;
  modsecurity::Transaction tx(&ms, &rules, nullptr);
  int uri = tx.processURI("/fruit", method.c_str(), "1.1");
  int headers = tx.processRequestHeaders();
  std::cout << "TX " << ++index << " METHOD " << method << " URI " << uri << " HEADERS " << headers << " MESSAGES " << tx.m_rulesMessages.size() << '\n';
  for (const auto &msg: tx.m_rulesMessages)
   std::cout << " RULE " << msg.m_rule.m_ruleId << " MSG_HEX " << hex(msg.m_message) << " DATA_HEX " << hex(msg.m_data) << '\n';
 }
}

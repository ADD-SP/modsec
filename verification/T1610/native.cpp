#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <iomanip>
#include <sstream>
std::string hex(const std::string &s) {
  std::ostringstream out;
  for (unsigned char c : s) out << std::hex << std::setfill('0') << std::setw(2) << static_cast<unsigned>(c);
  return out.str();
}
int main(int argc, char **argv) {
  if (argc != 3) return 2;
  std::string mode = argv[1], path = argv[2];
  std::ifstream in(path, std::ios::binary);
  if (!in) return 3;
  std::string bytes((std::istreambuf_iterator<char>(in)), {});
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet rules;
  std::cout << "version=" << engine.whoAmI() << "\nmode=" << mode << " path=" << path << "\nconfig_hex=" << hex(bytes) << '\n';
  int loaded = mode == "file" ? rules.loadFromUri(path.c_str()) : rules.load(bytes.c_str(), path);
  std::cout << "load=" << loaded << " error_hex=" << hex(rules.getParserError()) << '\n';
  if (loaded < 0) return 4;
  std::cout << "label_set=" << rules.m_secWebAppId.m_set << " label_hex=" << hex(rules.m_secWebAppId.m_value) << '\n';
  for (int i=0; i<2; ++i) {
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    int uri = tx.processURI("/orchard/plum", "GET", "1.1");
    int headers = tx.processRequestHeaders();
    std::cout << "tx=" << i << " uri=" << uri << " request_headers=" << headers << '\n';
    for (const auto &m : tx.m_rulesMessages)
      std::cout << "event id=" << m.m_rule.m_ruleId << " message_hex=" << hex(m.m_message) << " data_hex=" << hex(m.m_data) << '\n';
  }
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
#include <string>

int main(int argc, char **argv) {
  if (argc != 2) return 2;
  modsecurity::ModSecurity engine;
  modsecurity::RulesSet rules;
  const int loaded = rules.loadFromUri(argv[1]);
  std::cout << "VERSION " << engine.whoAmI() << " LOAD " << loaded
            << " errors=" << std::quoted(rules.getParserError()) << "\n";
  if (loaded < 0) return 3;
  struct Case { const char *name; const char *type; const char *body; };
  const Case cases[] = {
    {"apple", "application/json", "{\"fruit\":\"apple\"}"},
    {"pear", "application/json", "{\"fruit\":\"pear\"}"},
    {"fig", "application/json", "{\"fruit\":\"fig\"}"},
    {"fresh_pear", "application/json", "{\"fruit\":\"pear\"}"},
    {"fresh_plain_pear", "text/plain", "{\"fruit\":\"pear\"}"},
  };
  for (const auto &item : cases) {
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    const std::string body(item.body);
    std::cout << "CASE " << item.name << " bytes=" << body.size()
              << " type=" << item.type << "\n";
    std::cout << "HOST uri rc=" << tx.processURI("/fruit?q=plum", "POST", "1.1") << "\n";
    std::cout << "HOST content_type rc=" << tx.addRequestHeader("Content-Type", item.type) << "\n";
    std::cout << "HOST content_length rc=" << tx.addRequestHeader("Content-Length", std::to_string(body.size())) << "\n";
    std::cout << "HOST request_headers rc=" << tx.processRequestHeaders() << "\n";
    std::cout << "HOST append_body rc=" << tx.appendRequestBody(
        reinterpret_cast<const unsigned char *>(body.data()), body.size()) << "\n";
    std::cout << "HOST request_body rc=" << tx.processRequestBody() << "\n";
    std::cout << "HOST logging rc=" << tx.processLogging() << "\n";
    for (const auto &message : tx.m_rulesMessages) {
      std::cout << "MESSAGE id=" << message.m_rule.m_ruleId
                << " phase=" << message.getPhase()
                << " msg=" << std::quoted(message.m_message)
                << " data=" << std::quoted(message.m_data) << "\n";
    }
  }
}

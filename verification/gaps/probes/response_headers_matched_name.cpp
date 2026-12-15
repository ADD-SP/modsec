#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
using namespace modsecurity;

static bool run(const std::string &label, const std::string &config,
                const std::string &header_name, const std::string &header_value) {
  ModSecurity engine;
  RulesSet rules;
  if (rules.load(config.c_str()) < 0) return false;
  Transaction tx(&engine, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/synthetic", "GET", "HTTP/1.1");
  tx.processRequestHeaders();
  if (!header_name.empty()) tx.addResponseHeader(header_name, header_value);
  tx.processResponseHeaders(200, "HTTP/1.1");
  ModSecurityIntervention intervention{};
  const bool blocked = tx.intervention(&intervention);
  std::cout << label << " blocked=" << blocked << " status="
            << (blocked ? intervention.status : 0) << '\n';
  return blocked;
}
int main() {
  const std::string direct = R"(SecRuleEngine On
SecRule RESPONSE_HEADERS "@streq orchard" "id:68030,phase:3,deny,status:450"
)";
  const std::string chain = R"(SecRuleEngine On
SecRule RESPONSE_HEADERS "@streq orchard" "id:68031,phase:3,deny,status:451,chain"
 SecRule MATCHED_VAR_NAME "@streq RESPONSE_HEADERS:X-Quince" "t:none"
)";
  const std::string bare = R"(SecRuleEngine On
SecRule RESPONSE_HEADERS "@streq orchard" "id:68032,phase:3,deny,status:452,chain"
 SecRule MATCHED_VAR_NAME "@streq RESPONSE_HEADERS" "t:none"
)";
  run("direct-positive", direct, "X-Quince", "orchard");
  run("chain-positive-qualified", chain, "X-Quince", "orchard");
  run("chain-bare-family", bare, "X-Quince", "orchard");
  run("chain-independent-header", chain, "X-Other", "orchard");
  run("chain-mixed-spelling", chain, "x-qUINCE", "orchard");
  run("chain-missing", chain, "", "");
  run("chain-independent-repeat", chain, "X-Quince", "orchard");
}

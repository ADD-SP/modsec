#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
using namespace modsecurity;

static bool run(const std::string &config, bool header) {
  ModSecurity engine;
  RulesSet rules;
  if (rules.load(config.c_str()) < 0) return false;
  Transaction tx(&engine, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/synthetic", "GET", "HTTP/1.1");
  tx.processRequestHeaders();
  if (header) tx.addResponseHeader("X-Quince", "orchard");
  tx.processResponseHeaders(200, "HTTP/1.1");
  ModSecurityIntervention intervention{};
  const bool blocked = tx.intervention(&intervention);
  std::cout << "blocked=" << blocked << " status="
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
  std::cout << "direct-positive "; run(direct, true);
  std::cout << "chain-positive "; run(chain, true);
  std::cout << "chain-missing "; run(chain, false);
  std::cout << "chain-independent-repeat "; run(chain, true);
}

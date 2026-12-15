#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdint>
#include <iostream>
#include <vector>
using namespace modsecurity;
static bool run(const char *label, const char *name, const char *value) {
  ModSecurity engine; RulesSet rules;
  const char *config = R"(SecRuleEngine On
SecRule RESPONSE_HEADERS_NAMES|!RESPONSE_HEADERS_NAMES:X-Omit "@streq X-Fruit" "id:68101,phase:3,pass,log,msg:'fruit-name'"
)";
  if (rules.load(config) < 0) return false;
  Transaction tx(&engine, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/fruit", "GET", "HTTP/1.1"); tx.processRequestHeaders();
  if (name) tx.addResponseHeader(name, value);
  tx.processResponseHeaders(200, "HTTP/1.1");
  std::vector<int64_t> ids(msc_get_rules_messages_size(&tx));
  msc_get_rules_messages_rule_ids(&tx, ids.data(), ids.size());
  bool hit = false; for (auto id : ids) hit |= id == 68101;
  std::cout << label << " logged=" << hit << '\n'; return hit;
}
int main() { run("retained-name-key", "X-Fruit", "plum"); run("value-only-control", "X-Pear", "X-Fruit"); run("omitted-name", "X-Omit", "X-Fruit"); }

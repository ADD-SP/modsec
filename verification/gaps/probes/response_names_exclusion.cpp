#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstdint>
#include <iostream>
#include <vector>
using namespace modsecurity;
static bool run(const char *label, const char *name1, const char *value1,
                const char *name2, const char *value2, bool expected) {
  ModSecurity engine; RulesSet rules;
  const char *config = R"(SecRuleEngine On
SecRule RESPONSE_HEADERS_NAMES|!RESPONSE_HEADERS_NAMES:X-Omit "@streq X-Fruit" "id:68101,phase:3,pass,log,msg:'fruit-name'"
)";
  int rc = rules.load(config);
  if (rc < 0) { std::cerr << label << " rules.load=" << rc << '\n'; return false; }
  Transaction tx(&engine, &rules, nullptr);
  if ((rc = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80)) < 0 ||
      (rc = tx.processURI("/fruit", "GET", "HTTP/1.1")) < 0 ||
      (rc = tx.processRequestHeaders()) < 0) {
    std::cerr << label << " request stage=" << rc << '\n'; return false;
  }
  if (name1 && (rc = tx.addResponseHeader(name1, value1)) < 0) {
    std::cerr << label << " first response header=" << rc << '\n'; return false;
  }
  if (name2 && (rc = tx.addResponseHeader(name2, value2)) < 0) {
    std::cerr << label << " second response header=" << rc << '\n'; return false;
  }
  if ((rc = tx.processResponseHeaders(200, "HTTP/1.1")) < 0) {
    std::cerr << label << " response stage=" << rc << '\n'; return false;
  }
  std::vector<int64_t> ids(msc_get_rules_messages_size(&tx));
  if (!ids.empty()) msc_get_rules_messages_rule_ids(&tx, ids.data(), ids.size());
  bool hit = false; for (auto id : ids) hit |= id == 68101;
  std::cout << label << " logged=" << hit << " expected=" << expected << '\n';
  return hit == expected;
}
int main() {
  bool ok = true;
  ok &= run("fruit-key-first", "X-Fruit", "plum", "X-Pear", "pear", true);
  ok &= run("fruit-key-second", "X-Pear", "pear", "X-Fruit", "plum", true);
  ok &= run("value-only", "X-Pear", "X-Fruit", "X-Omit", "X-Fruit", false);
  ok &= run("omitted-key", "X-Omit", "X-Fruit", nullptr, nullptr, false);
  ok &= run("empty-collection", nullptr, nullptr, nullptr, nullptr, false);
  ok &= run("request-name-control", "X-Apple", "X-Fruit", nullptr, nullptr, false);
  return ok ? 0 : 1;
}

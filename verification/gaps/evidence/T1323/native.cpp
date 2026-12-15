#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
int main(int argc, char **argv) {
 if (argc != 2) return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout << "load=" << rules.loadFromUri(argv[1]) << "\n";
 for (const auto &item : {std::pair<const char*, std::string>("omitted", ""), {"empty", ""}, {"apple", "apple"}}) {
  modsecurity::Transaction tx(&engine, &rules, item.first, nullptr);
  tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80); tx.processURI("/", "POST", "1.1");
  tx.addRequestHeader("Host", "localhost"); tx.addRequestHeader("Content-Type", "text/plain");
  int h=tx.processRequestHeaders();
  if (item.first[0] != 'o') tx.appendRequestBody(reinterpret_cast<const unsigned char*>(item.second.data()), item.second.size());
  int b=tx.processRequestBody(); modsecurity::ModSecurityIntervention out{}; bool hit=tx.intervention(&out);
  std::cout << item.first << " headers=" << h << " body=" << b << " intervention=" << hit << " status=" << out.status << " length=" << tx.getRequestBodyLength() << "\n";
 }
}

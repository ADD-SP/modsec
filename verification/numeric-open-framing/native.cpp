#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <fstream>
#include <iterator>
static void log_message(void *, const void *m) { std::cout << "log=" << static_cast<const char *>(m) << '\n'; }
int main(int argc, char **argv) {
 if (argc != 2) return 2;
 std::ifstream input(argv[1]); std::string source((std::istreambuf_iterator<char>(input)), {});
 modsecurity::ModSecurity engine; engine.setServerLogCb(log_message);
 std::cout << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules; int result = rules.load(source.c_str(), "numeric-fruit");
 std::cout << "load=" << result << '\n';
 if (result < 0) { std::cout << rules.getParserError(); return 0; }
 for (const char *method : {"HEAD", "GET", "HEAD"}) {
 modsecurity::Transaction tx(&engine,&rules,nullptr); tx.processURI("/fruit",method,"1.1");
 int headers = tx.processRequestHeaders();
 modsecurity::ModSecurityIntervention intervention{};
 bool hit = tx.intervention(&intervention);
 auto fruit = tx.m_collections.m_tx_collection->resolveFirst("fruit");
 std::cout << "method=" << method << " headers=" << headers << " intervention=" << hit << " status=" << intervention.status << " fruit=" << (fruit ? *fruit : "<absent>") << '\n';
 free(intervention.url); free(intervention.log);
 }
}

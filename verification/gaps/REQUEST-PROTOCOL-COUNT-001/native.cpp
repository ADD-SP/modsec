#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main(int argc, char **argv) {
 if(argc != 2) return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 int errors=rules.loadFromUri(argv[1]); std::cout << "load_errors=" << errors << " version=" << engine.whoAmI() << "\n";
 if(errors) return 1;
 for(int n=0;n<2;n++) { modsecurity::Transaction tx(&engine,&rules,nullptr);
  tx.processURI("/fruit/quince?label=yellow","HEAD","1.0");
  tx.processRequestHeaders(); tx.processRequestBody();
  tx.processResponseHeaders(200,"HTTP/1.1"); tx.processResponseBody(); tx.processLogging();
  std::cout << "transaction=" << n << " complete\n";
 }
}

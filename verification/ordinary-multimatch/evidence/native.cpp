#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
 if(argc!=3) return 2;
 std::ifstream f(argv[1]); std::string source((std::istreambuf_iterator<char>(f)), {});
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 std::cout << engine.whoAmI() << '\n';
 int loaded=rules.load(source.c_str()); std::cout << "load=" << loaded << " error=" << rules.getParserError() << '\n';
 if(loaded<0) return 0;
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 tx.processURI("/fruit", "GET", "1.1");
 tx.addRequestHeader("X-Fruit", argv[2]);
 int phase=tx.processRequestHeaders();
 modsecurity::ModSecurityIntervention it{}; it.status=200;
 bool active=tx.intervention(&it);
 std::cout << "phase=" << phase << " active=" << active << " status=" << it.status << '\n';
 free(it.url); free(it.log);
}

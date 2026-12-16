#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
int main(int argc, char **argv) { modsecurity::ModSecurity m; modsecurity::RulesSet rules; int n=rules.loadFromUri(argv[1]); std::cout << "VERSION " << m.whoAmI() << "\nLOAD " << n << " " << rules.getParserError() << "\n"; return 0; }

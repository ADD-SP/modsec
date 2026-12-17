#include <iostream>
#include <modsecurity/modsecurity.h>
int main() {modsecurity::ModSecurity engine; std::cout << engine.whoAmI() << '\n';}

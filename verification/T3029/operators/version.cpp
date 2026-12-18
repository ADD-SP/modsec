#include <modsecurity/modsecurity.h>
#include <iostream>
int main() { modsecurity::ModSecurity engine; std::cout << engine.whoAmI() << '\n'; }

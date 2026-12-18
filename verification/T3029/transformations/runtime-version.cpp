#include <iostream>
#include <modsecurity/modsecurity.h>
int main() { modsecurity::ModSecurity m; std::cout << m.whoAmI() << '\n'; }

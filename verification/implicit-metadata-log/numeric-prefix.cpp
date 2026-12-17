#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
static void log_message(void *, const void *m) { std::cout << "log=" << static_cast<const char *>(m) << '\n'; }
int main() {
 modsecurity::ModSecurity engine; engine.setServerLogCb(log_message);
 modsecurity::RulesSet rules;
 const char *source = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq POST\" \"id:886,phase:1,pass,accuracy:12x,maturity:-7tail\"\nSecRule REQUEST_METHOD \"@streq POST\" \"id:887,phase:1,pass,accuracy:+9.ignored,maturity:0x\"\n";
 std::cout << "source=" << source << "load=" << rules.load(source,"numeric-prefix") << '\n';
 modsecurity::Transaction tx(&engine,&rules,nullptr);tx.processURI("/fruit","POST","1.1");std::cout << "headers=" << tx.processRequestHeaders() << '\n';
}

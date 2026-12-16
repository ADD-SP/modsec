#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
int main() {
  modsecurity::ModSecurity engine;
  const std::string cases[] = {
    "SecRule REQUEST_HEADERS:X-Fruit \"@noMatch\" \"id:141201,phase:1,pass,log,msg:'pear canonical'\"\n",
    "SecRule REQUEST_HEADERS:X-Fruit \"@NoMaTcH pear\" \"id:141202,phase:1,pass,log,msg:'pear mixed argument'\"\n",
    "SecRule REQUEST_HEADERS:X-Fruit \"!@noMatch pear\" \"id:141203,phase:1,pass,log,msg:'pear negated'\"\n",
    "SecRule REQUEST_HEADERS:X-Fruit \"@noMatch pear\" \"id:141204,phase:1,pass,log,msg:'apple ordinary'\"\n",
    "SecRule REQUEST_HEADERS:X-Fruit \"@noMatch\" \"id:141205,phase:1,pass,log,msg:'apple noarg'\"\n",
    "SecRule REQUEST_HEADERS:X-Fruit \"@noSuchOperator pear\" \"id:141206,phase:1,pass,log\"\n"
  };
  for (const auto &rule : cases) {
    modsecurity::RulesSet rs;
    const std::string config = "SecRuleEngine On\n" + rule;
    const int rc = rs.load(config.c_str());
    std::cout << "LOAD " << rc << " RULE " << rule;
    if (rc < 0) std::cout << "ERROR " << rs.getParserError() << "\n";
  }
}

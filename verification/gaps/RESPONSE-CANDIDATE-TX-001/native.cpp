#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
#include <vector>
int main(int argc, char **argv) {
  modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
  std::cout << "version " << engine.whoAmI() << "\n";
  if (rules.loadFromUri(argv[1]) < 0) { std::cerr << rules.m_parserError.str(); return 2; }
  struct Case { const char *label; std::vector<std::pair<std::string,std::string>> headers; };
  std::vector<Case> cases = {
    {"two", {{"X-Fruit","ripe"},{"x-fruit","ripe"}}},
    {"three", {{"X-Fruit","ripe"},{"x-fruit","ripe"},{"X-Other","ripe"}}},
    {"reversed", {{"x-fruit","ripe"},{"X-Fruit","ripe"}}},
    {"single", {{"X-Fruit","ripe"}}}, {"miss", {{"X-Fruit","green"}}},
    {"interleaved", {{"X-Fruit","ripe"},{"X-Other","ripe"},{"X-Fruit","ripe"}}},
    {"fresh", {{"X-Fruit","ripe"},{"x-fruit","ripe"}}}
  };
  for (auto &c : cases) {
    modsecurity::Transaction tx(&engine,&rules,nullptr); tx.processRequestHeaders();
    for (auto &h:c.headers) tx.addResponseHeader(h.first.c_str(),h.second.c_str());
    int rc=tx.processResponseHeaders(200,"HTTP/1.1 200 OK");
    std::cout << c.label << " rc=" << rc << " messages=" << tx.m_rulesMessages.size() << "\n";
    for (const auto &m : tx.m_rulesMessages) std::cout << "  " << m.m_rule.m_ruleId << " " << m.m_message << "\n";
  }
}

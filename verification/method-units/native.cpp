#include <iostream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"

static const std::string first =
    "SecRuleEngine On\n"
    "SecRule REQUEST_METHOD \"@streq PEAR\" "
    "\"id:995910,phase:1,deny,status:410,msg:'first-fruit'\"\n";
static const std::string second =
    "SecRule REQUEST_METHOD \"@streq PEAR\" "
    "\"id:995911,phase:1,deny,status:411,msg:'second-fruit'\"\n";

static int load_pair(const std::string& a, const std::string& b) {
  modsecurity::RulesSet rules;
  const int x = rules.load(a.c_str(), "first-fruit.conf");
  if (x < 0) { std::cout << "first_error=" << rules.getParserError() << "\n"; return -1; }
  const int y = rules.load(b.c_str(), "second-fruit.conf");
  if (y < 0) { std::cout << "second_error=" << rules.getParserError() << "\n"; return -1; }
  std::cout << "accepted first_rules=" << x << " second_rules=" << y;
  modsecurity::ModSecurity ms;
  modsecurity::Transaction tx(&ms, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/fruit", "PEAR", "1.1");
  tx.addRequestHeader("Host", "localhost");
  const int phase1 = tx.processRequestHeaders();
  modsecurity::ModSecurityIntervention intervention{};
  const bool blocked = tx.intervention(&intervention);
  std::cout << " phase1=" << phase1 << " intervention=" << blocked;
  if (blocked) std::cout << " status=" << intervention.status;
  std::cout << " messages=";
  std::cout << "\n";
  modsecurity::msc_intervention_cleanup(&intervention);
  return 0;
}

int main() {
  std::cout << "ordered "; load_pair(first, second);
  std::cout << "duplicate ";
  modsecurity::RulesSet duplicate;
  std::string dup1 = "SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:995912,phase:1,pass\"\n";
  std::string dup2 = "SecRule REQUEST_METHOD \"@streq APPLE\" \"id:995912,phase:1,pass\"\n";
  const int d1 = duplicate.load(dup1.c_str(), "first-fruit.conf");
  const int d2 = duplicate.load(dup2.c_str(), "second-fruit.conf");
  std::cout << "first=" << d1 << " second=" << d2;
  if (d2 < 0) std::cout << " error=" << duplicate.getParserError();
  std::cout << "\n";

  std::cout << "unsupported_chain ";
  modsecurity::RulesSet chain;
  const int c1 = chain.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq PEAR\" \"id:995913,phase:1,chain\"\n", "chain-first.conf");
  const int c2 = c1 < 0 ? c1 : chain.load("SecRule REQUEST_METHOD \"@streq APPLE\" \"phase:1,deny\"\n", "chain-second.conf");
  std::cout << "first=" << c1 << " second=" << c2;
  if (c2 < 0) std::cout << " error=" << chain.getParserError();
  std::cout << "\n";
  return 0;
}

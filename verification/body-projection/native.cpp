// Public-API synthetic body-selector replay; no internal variable getters.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
int main(int argc, char **argv) {
  if (argc != 6 && !(argc == 7 && std::string(argv[6]) == "--skip-request-body")) return 2;
  std::ifstream file(argv[1]);
  if (!file) return 2;
  std::string source((std::istreambuf_iterator<char>(file)), {});
  modsecurity::ModSecurity engine;
  std::cout << "runtime=" << engine.whoAmI() << '\n';
  modsecurity::RulesSet rules;
  int loaded = rules.load(source.c_str());
  std::cout << "load=" << loaded << '\n';
  if (loaded < 0) { std::cout << rules.getParserError() << '\n'; return 0; }
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/fruit", "POST", "1.1");
  tx.addRequestHeader("Content-Type", argv[2]);
  auto report = [&](const char *stage, int result) {
    modsecurity::ModSecurityIntervention intervention{};
    bool blocked = tx.intervention(&intervention);
    std::cout << stage << " result=" << result << " intervention=" << blocked
              << " status=" << intervention.status << " messages=";
    for (const auto &message : tx.m_rulesMessages) std::cout << '[' << message.m_message << ']';
    std::cout << '\n';
    modsecurity::msc_intervention_cleanup(&intervention);
  };
  report("p1", tx.processRequestHeaders());
  report("append-request", tx.appendRequestBody(reinterpret_cast<const unsigned char*>(argv[4]), std::string(argv[4]).size()));
  if (argc == 6) report("p2", tx.processRequestBody());
  tx.addResponseHeader("Content-Type", argv[3]);
  report("p3", tx.processResponseHeaders(200, "HTTP/1.1"));
  report("append-response", tx.appendResponseBody(reinterpret_cast<const unsigned char*>(argv[5]), std::string(argv[5]).size()));
  report("p4", tx.processResponseBody());
  report("p5", tx.processLogging());
}

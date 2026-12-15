#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>

int main() {
  modsecurity::ModSecurity engine;
  const struct { const char *input; const char *decoded; } cases[] = {
      {"/fruit/pear&amp;apple", "/fruit/pear&apple"},
      {"/fruit/pear&period;apple", "/fruit/pear.apple"},
      {"/fruit/pe&ampar", "/fruit/pe&ampar"},
      {"/fruit/pe&AMP;ar", "/fruit/pe&ar"},
      {"/fruit/pe&unknown;ar", "/fruit/pe&unknown;ar"},
      {"/fruit/pe&#97;r", "/fruit/pear"},
      {"/fruit/pe&#65;r", "/fruit/peAr"},
      {"/fruit/pear&#38applex", "/fruit/pear&applex"},
      {"/fruit/pear&#38apple", "/fruit/pear&apple"},
  };
  for (const auto &test : cases) {
    modsecurity::RulesSet rules;
    const std::string source = std::string("SecRuleEngine On\n") +
        "SecRule REQUEST_URI_RAW \"@streq " + test.decoded +
        "\" \"id:98211,phase:1,deny,t:htmlEntityDecode\"\n";
    const int loaded = rules.load(source.c_str(), "fruit-label-control");
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI(test.input, "GET", "1.1");
    tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const bool hit = tx.intervention(&intervention);
    std::cout << test.input << " => " << test.decoded << " load=" << loaded
              << " deny=" << hit << " status=" << (hit ? intervention.status : 0)
              << '\n';
  }
  // Calibrate the same public transformation predicate on a header, leaving
  // URI parsing/setup out of this control.
  for (const auto &test : cases) {
    modsecurity::RulesSet rules;
    const std::string source = std::string("SecRuleEngine On\n") +
        "SecRule REQUEST_HEADERS:X-Fruit \"@streq " + test.decoded +
        "\" \"id:98217,phase:1,deny,t:htmlEntityDecode\"\n";
    const int loaded = rules.load(source.c_str(), "fruit-header-control");
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 1234, "127.0.0.1", 80);
    tx.processURI("/fruit/control", "GET", "1.1");
    tx.addRequestHeader("X-Fruit", test.input);
    tx.processRequestHeaders();
    modsecurity::ModSecurityIntervention intervention{};
    const bool hit = tx.intervention(&intervention);
    std::cout << "header " << test.input << " => " << test.decoded
              << " load=" << loaded << " deny=" << hit << " status="
              << (hit ? intervention.status : 0) << '\n';
  }
}

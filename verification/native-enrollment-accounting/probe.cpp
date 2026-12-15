// Synthetic-only public C++ API accounting probe for ModSecurity v3.0.17.
#include <array>
#include <cstddef>
#include <iostream>
#include <string>
#include <unordered_set>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_marker.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/rule_with_operator.h>
#include <modsecurity/rules_set.h>

namespace {
// Keep this byte sequence stable for independent synthetic-only comparisons.
const std::string kRules =
    "SecRuleEngine On\n"
    "SecRequestBodyAccess On\n"
    "SecResponseBodyAccess Off\n"
    "SecRequestBodyLimit 12345\n"
    "SecResponseBodyLimit 23456\n"
    "SecMarker START_FRUIT\n"
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:910001,phase:1,pass,chain\"\n"
    " SecRule ARGS:fruit \"@streq apple\" \"id:910002\"\n"
    "SecAction \"id:910003,phase:2,pass\"\n";

bool check(bool condition, const char* name) {
  if (!condition) std::cerr << "FAIL " << name << '\n';
  return condition;
}

int run() {
  modsecurity::RulesSet empty;
  const int empty_loaded = empty.load("");
  if (!check(empty_loaded == 0, "empty load return")) return 1;
  modsecurity::RulesSet rules;
  const int loaded = rules.load(kRules.c_str());
  bool ok = check(loaded >= 0, "load");
  if (loaded < 0) { std::cerr << "synthetic configuration rejected: " << rules.getParserError() << '\n'; return 1; }

  std::array<size_t, 8> phase_counts{};
  std::unordered_set<const modsecurity::Rule*> seen;
  size_t markers = 0, chains = 0, no_id = 0;
  for (int phase = 0; phase < modsecurity::Phases::NUMBER_OF_PHASES; ++phase) {
    const auto* group = rules.m_rulesSetPhases.at(phase);
    for (size_t i = 0; i < group->size(); ++i) {
      const auto rule = group->at(static_cast<int>(i));
      if (rule->isMarker()) { ++markers; continue; }
      if (!seen.insert(rule.get()).second) continue;
      if (rule->getPhase() >= 0 &&
          static_cast<size_t>(rule->getPhase()) < phase_counts.size())
        ++phase_counts[static_cast<size_t>(rule->getPhase())];
      auto* actions = dynamic_cast<modsecurity::RuleWithActions*>(rule.get());
      if (!actions || actions->m_ruleId < 0) ++no_id;
      if (actions && actions->m_chainedRuleChild) ++chains;
    }
  }
  ok &= check(markers == 7, "marker placement count");
  ok &= check(chains == 1, "chain count");
  ok &= check(no_id == 0, "no-id count");
  ok &= check(loaded == 9, "load return");
  ok &= check(phase_counts[2] == 1 && phase_counts[3] == 1,
              "effective phase counts by rule phase");
  ok &= check(rules.m_secRuleEngine == modsecurity::RulesSetProperties::EnabledRuleEngine,
              "engine effective value");
  ok &= check(rules.m_secRequestBodyAccess == modsecurity::RulesSetProperties::TrueConfigBoolean,
              "request body effective value");
  ok &= check(rules.m_secResponseBodyAccess == modsecurity::RulesSetProperties::FalseConfigBoolean,
              "response body effective value");
  ok &= check(rules.m_requestBodyLimit.m_value == 12345, "request limit effective value");
  ok &= check(rules.m_responseBodyLimit.m_value == 23456, "response limit effective value");
  if (ok) std::cout << "load=" << loaded << " effective_phase_counts=0,0,1,1,0 markers="
                    << markers << " chains=" << chains << " no_id=" << no_id
                    << " settings=On,On,Off,12345,23456\n";
  return ok ? 0 : 1;
}
}  // namespace

int main() { return run(); }

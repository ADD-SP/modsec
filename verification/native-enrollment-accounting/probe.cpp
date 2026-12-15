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
    "SecArgumentsLimit 77\n"
    "SecArgumentSeparator ;\n"
    "SecRequestBodyAccess Off\n"
    "SecResponseBodyAccess On\n"
    "SecMarker FRUIT_START\n"
    "SecAction \"id:711001,phase:1,pass\"\n"
    "SecRule REQUEST_METHOD \"@streq GET\" \"id:711002,phase:2,chain,pass\"\n"
    "SecRule REQUEST_URI \"@contains /fruit\" \"\"\n"
    "SecRule REQUEST_URI \"@contains /pear\" \"id:711003,phase:2,pass\"\n";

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
  ok &= check(loaded == 10, "load return");
  ok &= check(phase_counts[2] == 1 && phase_counts[3] == 2,
              "effective phase counts by rule phase");
  ok &= check(rules.m_secRuleEngine == modsecurity::RulesSetProperties::EnabledRuleEngine,
              "mode effective value");
  ok &= check(rules.m_argumentsLimit.m_value == 77, "arguments limit effective value");
  ok &= check(rules.m_secArgumentSeparator.m_value == ";", "separator effective value");
  ok &= check(rules.m_secRequestBodyAccess == modsecurity::RulesSetProperties::FalseConfigBoolean,
              "request body effective value");
  ok &= check(rules.m_secResponseBodyAccess == modsecurity::RulesSetProperties::TrueConfigBoolean,
              "response body effective value");
  if (ok) std::cout << "load=" << loaded << " groups_by_phase=0,1,2,0,0 chains="
                    << chains << " missing_ids=" << no_id
                    << " marker_placements=" << markers
                    << " settings=On,77,;,Off,On\n";
  return ok ? 0 : 1;
}
}  // namespace

int main() { return run(); }

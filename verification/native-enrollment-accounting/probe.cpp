// Synthetic-only public C++ API accounting probe for ModSecurity v3.0.17.
#include <array>
#include <algorithm>
#include <cstddef>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <unordered_set>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_marker.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/rule_with_operator.h>
#include <modsecurity/rules_set.h>
#include <openssl/sha.h>

namespace {
// Development-only opt-in: the CLI accepts no user-controlled URI. The fixed
// profile itself contains only Includes beneath the pinned CRS root.
constexpr const char *kProfile = "verification/native-enrollment-accounting/alternate-load-profile.conf";
constexpr const char *kProfileSha = "0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165";

bool profile_preflight() {
  std::ifstream input(kProfile, std::ios::binary);
  if (!input) return false;
  const std::string bytes((std::istreambuf_iterator<char>(input)), {});
  if (bytes.size() != 2165 || bytes.find("..") != std::string::npos ||
      bytes.find("Include /opt/owasp-crs-4.31.0/") == std::string::npos ||
      bytes.find("SecRuleEngine On\nSecRequestBodyAccess On\nSecRequestBodyLimit 13107200\nSecRequestBodyNoFilesLimit 131072\nSecResponseBodyAccess On\n") == std::string::npos ||
      bytes.rfind("SecResponseBodyAccess On\n") != bytes.size() - 25) return false;
  unsigned char digest[SHA256_DIGEST_LENGTH];
  SHA256(reinterpret_cast<const unsigned char *>(bytes.data()), bytes.size(), digest);
  static constexpr char hex[] = "0123456789abcdef";
  std::string actual;
  for (unsigned char byte : digest) { actual += hex[byte >> 4]; actual += hex[byte & 15]; }
  return actual == kProfileSha;
}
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

int main(int argc, char **argv) {
  if (argc == 1) return run();
  if (argc != 2 || std::string(argv[1]) != "--trusted-profile") {
    std::cerr << "usage: probe [--trusted-profile]\n";
    return 2;
  }
  if (!profile_preflight()) {
    std::cerr << "trusted profile preflight failed\n";
    return 1;
  }
  std::cout << "profile_preflight=ok bytes=2165 sha256=" << kProfileSha << '\n';
  return 0;
}

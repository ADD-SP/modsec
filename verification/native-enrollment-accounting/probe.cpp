// Synthetic-only public C++ API accounting probe for ModSecurity v3.0.17.
#include <array>
#include <algorithm>
#include <numeric>
#include <cstddef>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <unordered_set>
#include <unistd.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_marker.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/rule_with_operator.h>
#include <modsecurity/rules_set.h>
#include <openssl/sha.h>

namespace {
// Development-only opt-in: the CLI accepts no user-controlled URI. The fixed
// profile itself contains only Includes beneath the pinned CRS root.
constexpr const char *kProfile = "verification/crs_offline/fixed-startup-profile.conf";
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
    "SecRule REQUEST_URI \"@contains /pear\" \"id:711003,phase:2,pass\"\n"
    "SecRule REQUEST_METHOD \"@streq POST\" \"id:711004,phase:2,chain,pass\"\n"
    "SecRule REQUEST_URI \"@contains /fruit\" \"chain\"\n"
    "SecRule REQUEST_URI \"@contains /pear\" \"\"\n";

bool check(bool condition, const char* name) {
  if (!condition) std::cerr << "FAIL " << name << '\n';
  return condition;
}

int run() {
  // Cross-language canonical multiset KAT: identical records and byte format
  // are asserted in verification/enrollment-readback/src/lib.rs.
  const std::string shared_bytes = "1:9\n1:100\n2:10\n2:10\n";
  unsigned char shared_digest[SHA256_DIGEST_LENGTH];
  SHA256(reinterpret_cast<const unsigned char*>(shared_bytes.data()), shared_bytes.size(), shared_digest);
  static constexpr char shared_expected[] = "8b7a6b62d9a2a0fb18e7d94348644d31de4429e8ec2e9382464566bf47a079c9";
  static constexpr char hex_digits[] = "0123456789abcdef";
  std::string shared_hash;
  for (unsigned char byte : shared_digest) { shared_hash += hex_digits[byte >> 4]; shared_hash += hex_digits[byte & 15]; }
  if (!check(shared_hash == shared_expected, "cross-language numeric multiset digest")) return 1;
  modsecurity::RulesSet empty;
  const int empty_loaded = empty.load("");
  if (!check(empty_loaded == 0, "empty load return")) return 1;
  modsecurity::RulesSet rules;
  const int loaded = rules.load(kRules.c_str());
  bool ok = check(loaded >= 0, "load");
  if (loaded < 0) { std::cerr << "synthetic configuration rejected: " << rules.getParserError() << '\n'; return 1; }
  modsecurity::RulesSet invalid;
  if (!check(invalid.load("SecRuleEngine NotARealMode\n") < 0,
             "invalid configuration rejected")) return 1;

  // Native public phases are lifecycle enum values: 2=request headers,
  // 3=request body, ... 6=logging. Rust's rule phase numbering starts at 1.
  // Report a common rule-phase axis by subtracting two from native values >=2.
  std::array<size_t, 7> phase_counts{};
  size_t invalid_phase = 0;
  std::unordered_set<const modsecurity::Rule*> seen;
  size_t markers = 0, chains = 0, no_id = 0;
  std::map<size_t, size_t> chain_members;
  size_t retained_members = 0, standalone_groups = 0;
  std::array<size_t, modsecurity::Phases::NUMBER_OF_PHASES> marker_phases{};
  for (int phase = 0; phase < modsecurity::Phases::NUMBER_OF_PHASES; ++phase) {
    const auto* group = rules.m_rulesSetPhases.at(phase);
    for (size_t i = 0; i < group->size(); ++i) {
      const auto rule = group->at(static_cast<int>(i));
      if (rule->isMarker()) { ++markers; ++marker_phases[static_cast<size_t>(phase)]; continue; }
      if (!seen.insert(rule.get()).second) continue;
      size_t extent = 1;
      if (rule->getPhase() >= 2 && rule->getPhase() <= 6)
        ++phase_counts[static_cast<size_t>(rule->getPhase() - 1)];
      else ++invalid_phase;
      auto* actions = dynamic_cast<modsecurity::RuleWithActions*>(rule.get());
      if (!actions || actions->m_ruleId < 0) ++no_id;
      if (actions && actions->m_chainedRuleChild) {
        ++chains;
        auto child = actions->m_chainedRuleChild;
        while (child) {
          ++extent;
          auto* child_actions = dynamic_cast<modsecurity::RuleWithActions*>(child.get());
          child = child_actions ? child_actions->m_chainedRuleChild : nullptr;
        }
        ++chain_members[extent];
      } else {
        ++standalone_groups;
      }
      retained_members += extent;
    }
  }
  ok &= check(markers == 7, "marker placement count");
  ok &= check(chains == 2, "chain count");
  ok &= check(no_id == 0, "no-id count");
  ok &= check(retained_members == 7 && standalone_groups == 2 &&
              chain_members.size() == 2 && chain_members.at(2) == 1 && chain_members.at(3) == 1,
              "actual retained member extents");
  ok &= check(loaded == 11, "load return");
  ok &= check(phase_counts[1] == 1 && phase_counts[2] == 3,
              "effective phase counts by rule phase");
  ok &= check(rules.m_secRuleEngine == modsecurity::RulesSetProperties::EnabledRuleEngine,
              "mode effective value");
  ok &= check(rules.m_argumentsLimit.m_value == 77, "arguments limit effective value");
  ok &= check(rules.m_secArgumentSeparator.m_value == ";", "separator effective value");
  ok &= check(rules.m_secRequestBodyAccess == modsecurity::RulesSetProperties::FalseConfigBoolean,
              "request body effective value");
  ok &= check(rules.m_secResponseBodyAccess == modsecurity::RulesSetProperties::TrueConfigBoolean,
              "response body effective value");
  std::map<std::pair<int, long>, size_t> identities;
  seen.clear();
  for (int phase = 0; phase < modsecurity::Phases::NUMBER_OF_PHASES; ++phase) {
    const auto* group = rules.m_rulesSetPhases.at(phase);
    for (size_t i = 0; i < group->size(); ++i) {
      const auto rule = group->at(static_cast<int>(i));
      if (rule->isMarker() || !seen.insert(rule.get()).second) continue;
      auto* actions = dynamic_cast<modsecurity::RuleWithActions*>(rule.get());
      if (actions && actions->m_ruleId >= 0)
        ++identities[{rule->getPhase() - 1, actions->m_ruleId}];
    }
  }
  std::ostringstream canonical;
  for (const auto& item : identities)
    for (size_t n = 0; n < item.second; ++n)
      canonical << item.first.first << ':' << item.first.second << '\n';
  unsigned char digest[SHA256_DIGEST_LENGTH];
  const std::string canonical_bytes = canonical.str();
  SHA256(reinterpret_cast<const unsigned char*>(canonical_bytes.data()), canonical_bytes.size(), digest);
  static constexpr char hex[] = "0123456789abcdef";
  std::string hash;
  for (unsigned char byte : digest) { hash += hex[byte >> 4]; hash += hex[byte & 15]; }
  if (!check(hash == "4396a0e3ba0c2853f4ee42a2e8863c0f4254aef8e6bb947ce64b04c249fd1b47",
             "synthetic canonical digest")) return 1;
  const std::string changed = canonical_bytes + "2:999999\n";
  unsigned char changed_digest[SHA256_DIGEST_LENGTH];
  SHA256(reinterpret_cast<const unsigned char*>(changed.data()), changed.size(), changed_digest);
  if (!check(!std::equal(std::begin(digest), std::end(digest), std::begin(changed_digest)),
             "distinct synthetic digest")) return 1;
  if (ok) {
    std::cout << "load=" << loaded << " groups_by_phase=0,1,3,0,0 chains="
                    << chains << " missing_ids=" << no_id
                    << " marker_placements=" << markers
                    << " marker_phase_counts=";
    for (size_t i = 0; i < marker_phases.size(); ++i)
      std::cout << (i ? "," : "") << marker_phases[i];
    std::cout << " retained_members=" << retained_members
              << " standalone_groups=" << standalone_groups << " chain_members=";
    bool first = true;
    for (const auto& [extent, count] : chain_members) {
      std::cout << (first ? "" : ",") << extent << ':' << count;
      first = false;
    }
    std::cout << " ids_sha256=" << hash << " settings=On,77,;,Off,On\n";
  }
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
  modsecurity::RulesSet rules;
  const int loaded = rules.loadFromUri(kProfile);
  if (loaded < 0) {
    std::cerr << "trusted profile load failed: " << rules.getParserError() << '\n';
    return 1;
  }
  std::array<size_t, 7> phase_counts{};
  size_t invalid_phase = 0;
  std::unordered_set<const modsecurity::Rule*> seen;
  std::map<std::pair<int, long>, size_t> identities;
  size_t chains = 0, no_id = 0, markers = 0;
  size_t retained_members_v1 = 0, standalone_groups_v1 = 0;
  std::map<size_t, size_t> extent_histogram_v1;
  bool invalid_child_chain = false;
  for (int phase = 0; phase < modsecurity::Phases::NUMBER_OF_PHASES; ++phase) {
    const auto* group = rules.m_rulesSetPhases.at(phase);
    for (size_t i = 0; i < group->size(); ++i) {
      const auto rule = group->at(static_cast<int>(i));
      if (rule->isMarker()) { ++markers; continue; }
      if (!seen.insert(rule.get()).second) continue;
      const int effective = rule->getPhase();
      if (effective >= 2 && effective <= 6)
        ++phase_counts[static_cast<size_t>(effective - 1)];
      else ++invalid_phase;
      auto* actions = dynamic_cast<modsecurity::RuleWithActions*>(rule.get());
      if (!actions || actions->m_ruleId < 0) { ++no_id; continue; }
      identities[{effective - 1, actions->m_ruleId}]++;
      size_t extent = 1;
      if (actions->m_chainedRuleChild) {
        ++chains;
        auto child = actions->m_chainedRuleChild;
        std::unordered_set<const modsecurity::Rule*> child_seen;
        while (child) {
          if (!child_seen.insert(child.get()).second) {
            invalid_child_chain = true;
            break;
          }
          ++extent;
          auto* child_actions = dynamic_cast<modsecurity::RuleWithActions*>(child.get());
          if (!child_actions) {
            invalid_child_chain = true;
            break;
          }
          child = child_actions->m_chainedRuleChild;
        }
      } else {
        ++standalone_groups_v1;
      }
      retained_members_v1 += extent;
      ++extent_histogram_v1[extent];
    }
  }
  std::ostringstream canonical;
  for (const auto& item : identities)
    for (size_t n = 0; n < item.second; ++n)
      canonical << item.first.first << ':' << item.first.second << '\n';
  const std::string bytes = canonical.str();
  unsigned char digest[SHA256_DIGEST_LENGTH];
  SHA256(reinterpret_cast<const unsigned char*>(bytes.data()), bytes.size(), digest);
  static constexpr char hex[] = "0123456789abcdef";
  std::string hash;
  for (unsigned char byte : digest) { hash += hex[byte >> 4]; hash += hex[byte & 15]; }
  const size_t phase_total = std::accumulate(phase_counts.begin(), phase_counts.end(), size_t{0});
  const bool ok = loaded >= 0 && no_id == 0 && !invalid_child_chain && !seen.empty() && phase_total + invalid_phase == seen.size() &&
      rules.m_secRuleEngine == modsecurity::RulesSetProperties::EnabledRuleEngine &&
      rules.m_secRequestBodyAccess == modsecurity::RulesSetProperties::TrueConfigBoolean &&
      rules.m_requestBodyLimit.m_value == 13107200 &&
      rules.m_requestBodyNoFilesLimit.m_value == 131072 &&
      rules.m_secResponseBodyAccess == modsecurity::RulesSetProperties::TrueConfigBoolean;
  if (!ok) { std::cerr << "trusted profile accounting/settings KAT failed\n"; return 1; }
  std::cout << "profile_loaded=" << loaded << " load_instance=native-pid-" << getpid() << " unique_nonmarkers=" << seen.size()
            << " chains=" << chains << " missing_ids=" << no_id
            << " marker_placements=" << markers << " groups_by_phase=";
  for (size_t i = 0; i < modsecurity::Phases::NUMBER_OF_PHASES; ++i)
    std::cout << (i ? "," : "") << phase_counts[i];
  std::cout << " invalid_phase=" << invalid_phase << " ids_sha256=" << hash
            << " retained_members_v1=" << retained_members_v1
            << " extent_histogram_v1=";
  bool first_extent = true;
  for (const auto& [extent, count] : extent_histogram_v1) {
    std::cout << (first_extent ? "" : ",") << extent << ':' << count;
    first_extent = false;
  }
  std::cout << " standalone_groups_v1=" << standalone_groups_v1
            << " settings=On,On,13107200,131072,On\n";
  return 0;
}

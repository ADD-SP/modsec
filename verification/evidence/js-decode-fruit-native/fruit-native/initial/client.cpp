#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <set>
#include <sstream>
#include <string>
#include <vector>

std::string hex(const std::string& s) {
    std::ostringstream o;
    for (unsigned char c : s) o << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
    return o.str();
}
std::string exact(const std::string& s) {
    std::ostringstream o; o << "\\A";
    for (unsigned char c : s) o << "\\x" << std::hex << std::setw(2) << std::setfill('0') << unsigned(c);
    return o.str() + "\\z";
}
struct Fixture { std::string name, input, actions, expected; };
int main() {
    modsecurity::ModSecurity ms;
    std::cout << "runtime=" << ms.whoAmI() << "\n";
    const std::vector<Fixture> fixtures = {
        {"literal", "apple", "t:jsDecode", "apple"},
        {"u-first", R"(\u0061pple)", "t:jsDecode", "apple"},
        {"u-all", R"(\u0061\u0070\u0070\u006c\u0065)", "t:jsDecode", "apple"},
        {"u-capital", R"(\u0041pple)", "t:jsDecode", "Apple"},
        {"oct-first", R"(\141pple)", "t:jsDecode", "apple"},
        {"oct-all", R"(\141\160\160\154\145)", "t:jsDecode", "apple"},
        {"oct-peach", R"(p\145ach)", "t:jsDecode", "peach"},
        {"generic-first", R"(\apple)", "t:jsDecode", "apple"},
        {"generic-all", R"(\a\p\p\l\e)", "t:jsDecode", "apple"},
        {"generic-peach", R"(\p\e\a\c\h)", "t:jsDecode", "peach"},
        {"hex-first-control", R"(\x61pple)", "t:jsDecode", "apple"},
        {"hex-all-control", R"(\x61\x70\x70\x6c\x65)", "t:jsDecode", "apple"},
        {"unchanged-other-fruit", "peach", "t:jsDecode", "peach"},
        {"empty", "", "t:jsDecode", ""},
        {"none-u-negative", R"(\u0061pple)", "", R"(\u0061pple)"},
        {"none-oct-negative", R"(\141pple)", "", R"(\141pple)"},
        {"none-generic-negative", R"(\apple)", "", R"(\apple)"},
        {"none-hex-negative", R"(\x61pple)", "", R"(\x61pple)"},
        {"js-then-lower-u", R"(\u0041PPLE)", "t:jsDecode,t:lowercase", "apple"},
        {"lower-then-js-u", R"(\u0041PPLE)", "t:lowercase,t:jsDecode", "Apple"},
        {"js-then-lower-oct", R"(\101PPLE)", "t:jsDecode,t:lowercase", "apple"},
        {"lower-then-js-oct", R"(\101PPLE)", "t:lowercase,t:jsDecode", "Apple"},
        {"js-then-lower-generic", R"(\APPLE)", "t:jsDecode,t:lowercase", "apple"},
        {"lower-then-js-generic", R"(\APPLE)", "t:lowercase,t:jsDecode", "apple"},
    };
    bool all = true;
    std::ofstream manifest("fixtures/manifest.tsv");
    manifest << "name\tinput_hex\tactions\texpected_hex\n";
    for (const auto& f : fixtures) {
        manifest << f.name << '\t' << hex(f.input) << '\t' << f.actions << '\t' << hex(f.expected) << '\n';
        std::ofstream("fixtures/" + f.name + ".header", std::ios::binary) << f.input;
        std::vector<std::string> candidates = {f.expected, f.input, "apple", "Apple", "peach", "pear", ""};
        std::set<std::string> seen;
        std::ostringstream cfg;
        cfg << "SecRuleEngine On\nSecAuditEngine Off\n";
        int id = 51000;
        std::set<int> wanted;
        for (const auto& candidate : candidates) {
            if (!seen.insert(candidate).second) continue;
            ++id;
            if (candidate == f.expected) wanted.insert(id);
            cfg << "SecRule REQUEST_HEADERS:X-Fruit \"@rx " << exact(candidate) << "\" \"id:" << id
                << ",phase:1,pass,log,t:none";
            if (!f.actions.empty()) cfg << ',' << f.actions;
            cfg << ",msg:'predicate-" << id << "',logdata:'exact-hex-" << hex(candidate) << "'\"\n";
        }
        std::ofstream("fixtures/" + f.name + ".conf") << cfg.str();
        modsecurity::RulesSet rules;
        int loaded = rules.load(cfg.str().c_str());
        std::cout << "CASE " << f.name << " input_hex=" << hex(f.input) << " actions=" << f.actions
                  << " expected_hex=" << hex(f.expected) << " load=" << loaded << "\n";
        if (loaded < 0) { std::cout << rules.getParserError() << "\n"; all = false; continue; }
        modsecurity::Transaction tx(&ms, &rules, nullptr);
        int uri = tx.processURI("/fruit", "GET", "1.1");
        int header = tx.addRequestHeader(std::string("X-Fruit"), f.input);
        int phase = tx.processRequestHeaders();
        std::set<int> got;
        for (const auto& m : tx.m_rulesMessages) {
            got.insert(m.m_rule.m_ruleId);
            std::cout << " MARKER rule=" << m.m_rule.m_ruleId << " msg=" << m.m_message << " data=" << m.m_data << "\n";
        }
        bool pass = got == wanted;
        std::cout << " RETURNS uri=" << uri << " header=" << header << " phase=" << phase
                  << " predicate_set=" << (pass ? "PASS" : "FAIL") << "\n";
        all &= pass;
    }
    std::cout << "ALL=" << (all ? "PASS" : "FAIL") << "\n";
    return all ? 0 : 1;
}

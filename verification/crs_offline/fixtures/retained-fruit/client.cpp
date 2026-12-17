// SPDX-License-Identifier: MIT
// Fixed, offline synthetic fruit-only public-API consumer; no callback or hooks.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

static std::string hex(const std::string &s) {
    static const char *digits = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
static void snapshot(const modsecurity::Transaction &tx, int stage, const char *phase) {
    std::cout << "SNAPSHOT\t" << stage << '\t' << phase << '\t' << hex(tx.m_id)
              << '\t' << tx.m_rulesMessages.size() << '\n';
    unsigned int pos = 0;
    for (const auto &rm : tx.m_rulesMessages) {
        std::cout << "MESSAGE\t" << stage << '\t' << phase << '\t' << pos++
                  << '\t' << hex(rm.m_transaction.m_id) << '\t' << rm.m_rule.m_ruleId
                  << '\t' << rm.getPhase() << '\t' << hex(rm.m_message)
                  << '\t' << hex(rm.m_data) << '\t' << rm.m_tags.size();
        for (const auto &tag : rm.m_tags) std::cout << '\t' << hex(tag);
        std::cout << '\n';
    }
}
int main() {
    std::ifstream in("fruit.conf", std::ios::binary);
    if (!in) { std::cerr << "fruit.conf unavailable\n"; return 2; }
    const std::string rules((std::istreambuf_iterator<char>(in)), {});
    if (rules.find('\0') != std::string::npos) return 2;
    // Emit the bytes actually consumed by this load, rather than relying on
    // the caller's fixture name as evidence of input identity.
    std::cout << "LOAD_INPUT\t0\t" << hex(rules) << '\n';
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rs;
    std::cout << "VERSION\t" << engine.whoAmI() << '\n';
    const int load = rs.load(rules.c_str());
    std::cout << "LOAD\t" << load << '\t' << hex(rs.getParserError()) << '\n';
    if (load < 0) return 3;
    // This ordinal is created at the successful producer load boundary and
    // explicitly carried by every transaction; it is not inferred later.
    constexpr unsigned int load_instance = 0;
    std::cout << "LOAD_INSTANCE\t" << load_instance << "\treturn=" << load << '\n';
    // Exactly two fixed transactions; same engine and immutable ruleset.
    const char *uris[] = {"/fruit", "/vegetable"};
    for (int n = 0; n < 2; ++n) {
        modsecurity::Transaction tx(&engine, &rs, nullptr);
        std::cout << "TX\t" << n << '\t' << load_instance << '\t' << hex(tx.m_id) << '\t' << hex(uris[n])
                  << "\t474554\t312e31\n";
        std::cout << "ENGINE_STATE\t" << n << '\t' << tx.getRuleEngineState() << '\n';
        const int uri = tx.processURI(uris[n], "GET", "1.1");
        std::cout << "RETURN\t" << n << "\tURI\t" << uri << '\n';
        const int headers = tx.processRequestHeaders();
        std::cout << "RETURN\t" << n << "\tHEADERS\t" << headers << '\n';
        snapshot(tx, n, "HEADERS");
        const int logging = tx.processLogging();
        std::cout << "RETURN\t" << n << "\tLOGGING\t" << logging << '\n';
        snapshot(tx, n, "LOGGING");
    }
}

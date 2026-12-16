#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <iostream>
#include <memory>
#include <string>
#include <fstream>
#include <sstream>
#include <filesystem>

int main(int argc, char **argv) {
    const bool named_pair = argc == 3 && std::string(argv[1]) == "--named-pair-kat";
    if (argc != 1 && !named_pair) { std::cerr << "USAGE_ERROR\n"; return 10; }
    const auto fixture = named_pair ? std::filesystem::path(argv[2]) : std::filesystem::path(__FILE__).parent_path() / "fixtures.rules";
    std::ifstream input(fixture, std::ios::binary);
    std::ostringstream bytes; bytes << input.rdbuf();
    if (!input || bytes.str().empty()) { std::cerr << "FIXTURE_READ_ERROR " << fixture << '\n'; return 1; }
    if (named_pair) {
        static const char digits[] = "0123456789abcdef";
        std::cout << "READ binding=ordinary-labels/explicit-named-kat bytes=" << bytes.str().size() << " bytes_hex=";
        for (unsigned char ch : bytes.str()) std::cout << digits[ch >> 4] << digits[ch & 15];
        std::cout << '\n';
    }
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("ordinary-labels/1");
    modsecurity::RulesSet rules;
    if (rules.load(bytes.str().c_str()) < 0) { std::cerr << "LOAD_ERROR " << rules.getParserError() << '\n'; return 2; }
    if (named_pair) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const int c = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        std::cout << "CALL transaction=post stage=connection state=called return_code=" << c << '\n';
        const int u = c < 0 ? c : tx.processURI("/fruit/item", "POST", "1.1");
        if (c >= 0) std::cout << "CALL transaction=post stage=uri state=called return_code=" << u << '\n';
        const int h = u < 0 ? u : tx.addRequestHeader("X-Fruit", "pear");
        if (u >= 0) std::cout << "CALL transaction=post stage=header state=called return_code=" << h << '\n';
        const int phase = h < 0 ? h : tx.processRequestHeaders();
        if (h >= 0) std::cout << "CALL transaction=post stage=request_headers state=called return_code=" << phase << '\n';
        if (c < 0 || u < 0 || h < 0 || phase != 1) { std::cerr << "INVOCATION_ERROR\n"; return 3; }
        const auto *m = tx.m_rulesMessages.empty() ? nullptr : &tx.m_rulesMessages.front();
        modsecurity::ModSecurityIntervention observed{};
        const bool intervened = tx.intervention(&observed);
        std::cout << "KAT method=POST expected_outcome=Continue phase_return=" << phase << " host_effect=" << (intervened ? "intervention" : "continue") << (intervened ? " status=" + std::to_string(observed.status) : "") << " messages=" << tx.m_rulesMessages.size() << " id=" << (m ? m->m_rule.m_ruleId : 0) << " msg=" << (m ? m->m_message : "") << " data=" << (m ? m->m_data : "") << " tags=" << (m && !m->m_tags.empty() ? m->m_tags.front() : "") << ',' << (m && m->m_tags.size() > 1 ? m->m_tags.back() : "") << '\n';
        modsecurity::intervention::free(&observed);
        modsecurity::Transaction miss(&engine, &rules, nullptr);
        const int mc = miss.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        std::cout << "CALL transaction=fresh_get stage=connection state=called return_code=" << mc << '\n';
        const int mu = mc < 0 ? mc : miss.processURI("/fruit/item", "GET", "1.1");
        if (mc >= 0) std::cout << "CALL transaction=fresh_get stage=uri state=called return_code=" << mu << '\n';
        const int mp = mu < 0 ? mu : miss.processRequestHeaders();
        if (mu >= 0) std::cout << "CALL transaction=fresh_get stage=request_headers state=called return_code=" << mp << '\n';
        if (mc < 0 || mu < 0) { std::cerr << "NONMATCH_ERROR\n"; return 6; }
        modsecurity::ModSecurityIntervention miss_observed{};
        const bool miss_intervened = miss.intervention(&miss_observed);
        std::cout << "NONMATCH method=GET expected_outcome=Continue phase_return=" << mp << " host_effect=" << (miss_intervened ? "intervention" : "continue") << (miss_intervened ? " status=" + std::to_string(miss_observed.status) : "") << " messages=" << miss.m_rulesMessages.size() << '\n';
        modsecurity::intervention::free(&miss_observed);
        return 0;
    }
    int transaction_ordinal = 0;
    for (const auto &[method, fruit] : {std::pair{"GET", "pear"}, {"POST", "pear"}, {"GET", "pear"}, {"GET", "apple"}}) {
        ++transaction_ordinal;
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const int connection = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        std::cout << "CALL transaction=" << transaction_ordinal << " stage=connection state=called return_code=" << connection << '\n';
        const int setup = connection < 0 ? connection : tx.processURI("/fruit/item", method, "1.1");
        if (connection >= 0) std::cout << "CALL transaction=" << transaction_ordinal << " stage=uri state=called return_code=" << setup << '\n';
        const int header = setup < 0 ? setup : tx.addRequestHeader("X-Fruit", fruit);
        if (setup >= 0) std::cout << "CALL transaction=" << transaction_ordinal << " stage=header state=called return_code=" << header << '\n';
        const int phase = header < 0 ? header : tx.processRequestHeaders();
        if (header >= 0) std::cout << "CALL transaction=" << transaction_ordinal << " stage=request_headers state=called return_code=" << phase << '\n';
        if (connection < 0 || setup < 0 || header < 0 || phase < 0) { std::cerr << "INVOCATION_ERROR method=" << method << " returns=" << connection << ',' << setup << ',' << header << ',' << phase << '\n'; return 3; }
        if (phase != 1) { std::cerr << "PHASE_RESULT_MISMATCH method=" << method << " expected=1 actual=" << phase << '\n'; return 8; }
        if (tx.m_it.disruptive != 0 || tx.m_it.status != 200) { std::cerr << "INTERVENTION_MISMATCH method=" << method << " disruptive=" << tx.m_it.disruptive << " status=" << tx.m_it.status << '\n'; return 9; }
        std::cout << "method=" << method << " uri=/fruit/item fruit=" << fruit << " phase_raw=" << phase << " messages=" << tx.m_rulesMessages.size() << '\n';
        const bool matched = std::string(method) == "POST";
        if (tx.m_rulesMessages.size() != (matched ? 1u : 0u)) { std::cerr << "MESSAGE_COUNT_MISMATCH\n"; return 4; }
        if (matched) {
            const auto &m = tx.m_rulesMessages.front();
            std::cout << "  id=" << m.m_rule.m_ruleId << " msg=" << m.m_message << " data=" << m.m_data << " tags=";
            for (const auto &tag : m.m_tags) std::cout << '[' << tag << ']';
            std::cout << '\n';
            if (m.m_rule.m_ruleId != 6501 || m.m_message != "fruit method" || m.m_data != "method-data" || m.m_tags.size() != 2 || m.m_tags.front() != "fruit:synthetic" || m.m_tags.back() != "fruit:ordered") { std::cerr << "MESSAGE_CONTENT_MISMATCH\n"; return 5; }
            if (m.m_isDisruptive) { std::cerr << "PASS_RULE_DISRUPTED\n"; return 6; }
        }
    }
    modsecurity::RulesSet rejected;
    if (rejected.load("SecRuleEngine InvalidMode\n") >= 0) { std::cerr << "NEGATIVE_CONTROL_UNEXPECTEDLY_ACCEPTED\n"; return 7; }
    std::cout << "reject-control=load-error parser_error=" << rejected.getParserError() << " transaction=not-created\n";
}

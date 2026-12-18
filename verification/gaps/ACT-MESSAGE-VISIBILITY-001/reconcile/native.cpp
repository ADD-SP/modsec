// Local ordinary-label public-API probe; no native source changes.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <vector>

static std::string row(const char *channel, const modsecurity::RuleMessage &m) {
    std::ostringstream out;
    out << channel << '|' << m.m_rule.m_ruleId << '|' << m.m_message << '|' << m.m_data;
    for (const auto &tag : m.m_tags) out << '|' << tag;
    return out.str() + '\n';
}
static void logger(void *data, const void *message) {
    auto *events = static_cast<std::vector<std::string> *>(data);
    events->push_back(row("delivery", *static_cast<const modsecurity::RuleMessage *>(message)));
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::string root = argv[1];
    modsecurity::ModSecurity engine;
    std::cerr << "runtime=" << engine.whoAmI() << '\n';
    engine.setServerLogCb(logger, modsecurity::RuleMessageLogProperty);
    for (const auto &mode : {"memory", "file"}) {
        std::ifstream cases(root + "/cases.txt");
        if (!cases) return 3;
        for (std::string name; std::getline(cases, name);) {
            auto path = root + "/fixtures/" + name + ".conf";
            std::ifstream input(path);
            std::ostringstream source; source << input.rdbuf();
            if (!input) return 4;
            modsecurity::RulesSet rules;
            int loaded = std::string(mode) == "memory" ? rules.load(source.str().c_str()) : rules.loadFromUri(path.c_str());
            std::cout << "case|" << mode << '|' << name << '|' << (loaded < 0 ? "reject" : "accept") << '\n';
            if (loaded < 0) {
                std::cerr << mode << '|' << name << '|' << rules.getParserError();
                continue;
            }
            if (loaded != 3) throw std::runtime_error("rule count");
            for (const auto &method : {"GET", "HEAD", "GET"}) {
                std::cout << "request|" << method << '\n';
                std::vector<std::string> events;
                modsecurity::Transaction tx(&engine, &rules, &events);
                if (tx.processURI("/orchard", method, "1.1") != 1 || tx.processRequestHeaders() != 1)
                    throw std::runtime_error("phase result");
                if (tx.m_it.disruptive || tx.m_it.status != 200) throw std::runtime_error("intervention");
                std::cout << "outcome|continue\n";
                for (const auto &event : events) std::cout << event;
                for (const auto &m : tx.m_rulesMessages) std::cout << row("retained", m);
            }
        }
    }
}

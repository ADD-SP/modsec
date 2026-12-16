// Local offline synthetic conformance consumer. Public unmodified v3.0.17 API only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

std::string hex(const std::string &s) {
    static const char digits[] = "0123456789abcdef";
    std::string out;
    for (unsigned char c : s) { out += digits[c >> 4]; out += digits[c & 15]; }
    return out;
}
struct Context { std::string name; int transaction; std::string stage; };
void log_callback(void *data, const void *message) {
    auto &c = *static_cast<Context *>(data);
    auto &m = *static_cast<const modsecurity::RuleMessage *>(message);
    std::cout << "HOST\t" << c.name << '\t' << c.transaction << '\t' << c.stage
              << '\t' << m.m_rule.m_ruleId << '\t' << hex(m.m_message) << '\t' << hex(m.m_data) << '\n';
}
void retained(const Context &c, const modsecurity::Transaction &tx) {
    unsigned index = 0;
    for (const auto &m : tx.m_rulesMessages) {
        std::cout << "RETAINED\t" << c.name << '\t' << c.transaction << '\t' << c.stage
                  << '\t' << index++ << '\t' << m.m_rule.m_ruleId << '\t' << hex(m.m_message)
                  << '\t' << hex(m.m_data) << '\t' << hex(m.m_rule.getFileName())
                  << '\t' << m.m_rule.getLineNumber() << '\n';
    }
}
int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log_callback, modsecurity::RuleMessageLogProperty);
    std::cout << "VERSION\t" << engine.whoAmI() << '\n';
    std::ifstream manifest(argv[1]);
    if (!manifest) return 3;
    std::string row;
    while (std::getline(manifest, row)) {
        std::istringstream fields(row);
        std::string name, mode, path;
        std::getline(fields, name, '\t'); std::getline(fields, mode, '\t'); std::getline(fields, path);
        modsecurity::RulesSet rules;
        int loaded;
        if (mode == "file") loaded = rules.loadFromUri(path.c_str());
        else {
            std::ifstream input(path, std::ios::binary);
            std::string content((std::istreambuf_iterator<char>(input)), std::istreambuf_iterator<char>());
            loaded = rules.load(content.c_str(), path);
        }
        std::cout << "LOAD\t" << name << '\t' << mode << '\t' << loaded << '\t' << hex(rules.getParserError()) << '\n';
        if (loaded < 0) continue;
        const std::vector<std::string> methods = {"PUT", "GET", "PUT"};
        for (unsigned n = 0; n < methods.size(); ++n) {
            Context context{name, static_cast<int>(n), "metadata"};
            modsecurity::Transaction tx(&engine, &rules, &context);
            for (int phase = 0; phase < 8; ++phase) {
                auto *entries = rules.m_rulesSetPhases.at(phase);
                for (size_t i = 0; i < entries->size(); ++i) {
                    auto rule = std::dynamic_pointer_cast<modsecurity::RuleWithActions>(entries->at(i));
                    if (rule) std::cout << "META\t" << name << '\t' << n << '\t' << phase << '\t' << rule->m_ruleId
                        << '\t' << hex(rule->msg(&tx)) << '\t' << hex(rule->getFileName()) << '\t' << rule->getLineNumber() << '\n';
                }
            }
            context.stage = "connection";
            int rc = tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 8080);
            std::cout << "STAGE\t" << name << '\t' << n << '\t' << context.stage << '\t' << rc << '\n';
            context.stage = "uri";
            rc = tx.processURI("/grove", methods[n].c_str(), "1.1"); // URI, method, version.
            std::cout << "STAGE\t" << name << '\t' << n << '\t' << context.stage << '\t' << rc << '\t' << methods[n] << '\n';
            context.stage = "headers"; rc = tx.processRequestHeaders();
            std::cout << "STAGE\t" << name << '\t' << n << '\t' << context.stage << '\t' << rc << '\n';
            retained(context, tx);
            context.stage = "body"; rc = tx.processRequestBody();
            std::cout << "STAGE\t" << name << '\t' << n << '\t' << context.stage << '\t' << rc << '\n';
            retained(context, tx);
        }
    }
    return 0;
}

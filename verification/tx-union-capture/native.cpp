#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>

static void callback(void *, const void *payload) {
    const auto &message = *static_cast<const modsecurity::RuleMessage *>(payload);
    std::cout << "callback id=" << message.m_rule.m_ruleId
              << " message=" << std::quoted(message.m_message)
              << " data=" << std::quoted(message.m_data) << "\n";
}

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    const std::string path = argv[2];
    std::ifstream input(path, std::ios::binary);
    if (!input) return 3;
    std::ostringstream buffer;
    buffer << input.rdbuf();
    const std::string bytes = buffer.str();
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    const std::string mode = argv[1];
    std::cout << "runtime=" << std::quoted(engine.whoAmI()) << "\n";
    int loaded;
    if (mode == "text") loaded = rules.load(bytes.c_str());
    else if (mode == "file") loaded = rules.loadFromUri(path.c_str());
    else if (mode == "labeled") loaded = rules.load(bytes.c_str(), "fruit-label.conf");
    else return 4;
    std::cout << "mode=" << mode << " file=" << path << " bytes=" << bytes.size()
              << " load=" << loaded << " error=" << std::quoted(rules.getParserError()) << "\n";
    if (loaded < 0) return 0;
    for (const char *method : {"POST", "GET", "POST"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        const int uri = tx.processURI("/fruit?pear=peach&pear=plum", method, "HTTP/1.1");
        const int headers = tx.processRequestHeaders();
        const int body = tx.processRequestBody();
        const int logging = tx.processLogging();
        std::cout << "body=" << body << " logging=" << logging << "\n";
        modsecurity::ModSecurityIntervention intervention{};
        const bool intervened = tx.intervention(&intervention);
        std::cout << "method=" << method << " uri=" << uri << " headers=" << headers
                  << " intervention=" << intervened << " status=" << intervention.status
                  << " disruptive=" << intervention.disruptive
                  << " messages=" << tx.m_rulesMessages.size() << "\n";
        for (const auto &message : tx.m_rulesMessages) {
            std::cout << "id=" << message.m_rule.m_ruleId
                      << " message=" << std::quoted(message.m_message)
                      << " data=" << std::quoted(message.m_data) << "\n";
        for (const auto &tag : message.m_tags) std::cout << "tag=" << std::quoted(tag) << "\n";
        }
        free(intervention.url);
        free(intervention.log);
    }
}

// Offline synthetic public-API Native serializer observations; no file writer.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main() {
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    for (const char *parts : {"AHZ", "ADZ", "AGZ", "AIZ", "AJZ", "AKZ", "ABIJDEFHZ", "AKJIHGFEDCBZ"}) {
        modsecurity::RulesSet rules;
        std::string config = std::string("SecRuleEngine On\nSecAuditEngine On\nSecAuditLogParts ") + parts + "\n";
        int loaded = rules.load(config.c_str(), "synthetic");
        if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
        modsecurity::Transaction tx(&engine, &rules, "pear", nullptr);
        std::cout << "CASE " << parts << '\n' << config;
        std::cout << "PHASES " << tx.processConnection("192.0.2.1",1234,"192.0.2.2",80) << ' '
                  << tx.processURI("/garden", "GET", "1.1") << ' '
                  << tx.processRequestHeaders() << ' ' << tx.processResponseHeaders(200, "1.1") << ' '
                  << tx.processLogging() << '\n';
        // Native's public part mask uses each letter's alphabetic offset plus one (Z is the final flag).
        int mask = 0;
        for (char part : std::string(parts)) mask |= part == 'Z' ? 4096 : 1 << (part - 'A' + 1);
        std::cout << tx.toOldAuditLogFormat(mask, "-fruit--", "") << "END\n";
    }
}

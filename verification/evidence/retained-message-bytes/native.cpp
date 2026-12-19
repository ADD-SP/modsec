// Author-side byte probe; links only to the unmodified v3.0.17 reference.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/audit_log.h>
#include <fstream>
#include <iomanip>
#include <iostream>
static void hex(const std::string &value) {
    for (unsigned char byte : value)
        std::cout << std::hex << std::setfill('0') << std::setw(2) << unsigned(byte);
    std::cout << std::dec << '\n';
}
static void callback(void *, const void *record) {
    const auto &message = *static_cast<const modsecurity::RuleMessage *>(record);
    std::cout << "CALL_MESSAGE_HEX\t";
    hex(message.m_message);
}
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    modsecurity::ModSecurity engine;
    std::cout << "VERSION\t" << engine.whoAmI() << '\n';
    engine.setServerLogCb(callback, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules;
    const int loaded = rules.loadFromUri(argv[1]);
    std::cout << "LOAD\t" << loaded << '\n';
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("192.0.2.1", 1234, "192.0.2.2", 80);
    tx.processURI("/orchard%2ftwo?q=pear", "PUT", "1.1");
    tx.addRequestHeader("Host", "orchard.invalid");
    tx.addRequestHeader("X-Fruit", std::string("\xff\n", 2));
    tx.processRequestHeaders();
    tx.processLogging();
    for (const auto &message : tx.m_rulesMessages) {
        std::cout << "KEEP_MESSAGE_HEX\t";
        hex(message.m_message);
    }
    const int parts = modsecurity::audit_log::AuditLog::AAuditLogPart
        | modsecurity::audit_log::AuditLog::HAuditLogPart | modsecurity::audit_log::AuditLog::ZAuditLogPart;
    const std::string json = tx.toJSON(parts);
    const std::string serial = tx.toOldAuditLogFormat(parts, "", "");
    std::ofstream(std::string(argv[2]) + ".json", std::ios::binary) << json;
    std::ofstream(std::string(argv[2]) + ".serial", std::ios::binary) << serial;
    std::cout << "JSON_HEX\t"; hex(json);
    std::cout << "SERIAL_HEX\t"; hex(serial);
}

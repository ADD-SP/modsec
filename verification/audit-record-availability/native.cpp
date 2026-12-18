// Local benign public-API controls; no oracle changes or network I/O.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <iterator>
int main(int argc, char **argv) {
    if (argc != 2 || !std::filesystem::is_directory(argv[1])) return 2;
    for (int denied : {0, 1}) for (const std::string version : {"1.0", ""}) {
        const auto path = std::filesystem::path(argv[1]) / (std::to_string(denied) + (version.empty() ? "-empty.log" : "-version.log"));
        modsecurity::ModSecurity engine;
        modsecurity::RulesSet rules;
        const std::string source = "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Serial\nSecAuditLogParts ABFHZ\nSecAuditLog " + path.string() + "\nSecRule REQUEST_METHOD \"@streq POST\" \"id:8761,phase:1,deny,status:418,msg:'garden'\"\n";
        if (rules.load(source.c_str(), "garden.conf") < 0) { std::cerr << rules.getParserError(); return 2; }
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        if (tx.processConnection("192.0.2.1", 1234, "192.0.2.2", 80) != 1 || tx.processURI("/garden", denied ? "POST" : "GET", version.c_str()) != 1 || tx.processRequestHeaders() != 1) return 2;
        modsecurity::ModSecurityIntervention intervention{};
        intervention.status = 200;
        const bool active = tx.intervention(&intervention);
        const int status = active ? intervention.status : 200;
        free(intervention.log); free(intervention.url);
        if (active != bool(denied) || status != (denied ? 418 : 200)) return 1;
        tx.addResponseHeader("Content-Length", "0");
        if (tx.processResponseHeaders(status, "HTTP/2") != 1 || tx.processLogging() != 1) return 2;
        std::ifstream file(path, std::ios::binary);
        const std::string record((std::istreambuf_iterator<char>(file)), {});
        const auto protocol = "HTTP/" + version;
        const bool known = record.find(protocol + " " + std::to_string(status) + "\nContent-Length: 0\n") != std::string::npos && record.find(denied ? "[id \"8761\"]" : "---H--") != std::string::npos;
        std::cout << denied << '\t' << version << '\t' << status << '\t' << record.size() << '\t' << known << '\n';
        if (!known) return 1;
    }
}

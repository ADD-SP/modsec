// Bounded author comparison: pristine v3.0.17 public API, inert synthetic inputs.
// The caller supplies a fresh private directory; all writes stay below it.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <iostream>
#include <string>

int main(int argc, char **argv) {
    if (argc != 2 || !std::filesystem::is_directory(argv[1])) return 2;
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    int ordinal = 0;
    for (const std::string kind : {"Serial", "Concurrent"}) {
        for (const std::string mode : {"on", "relevantonly"}) {
            for (int variant = 0; variant < 4; ++variant) {
                const auto root = std::filesystem::path(argv[1]) / std::to_string(++ordinal);
                if (!std::filesystem::create_directory(root)) return 2;
                std::string action;
                const std::string ctl = "ctl:auditEngine=" + mode;
                if (variant == 0) action = "SecAction \"id:9801,phase:1,pass,nolog," + ctl + "\"\n";
                if (variant == 1) action = "SecRule REQUEST_METHOD \"@streq POST\" \"id:9802,phase:2,pass,nolog," + ctl + "\"\n";
                if (variant == 2) action = "SecRule REQUEST_METHOD \"@streq GET\" \"id:9803,phase:1,pass,nolog,chain\"\nSecRule REQUEST_URI \"@streq /garden\" \"" + ctl + "\"\n";
                if (variant == 3) action = "SecAction \"id:9804,phase:1,pass,nolog," + ctl + "\"\nSecRuleRemoveById 9804\n";
                const std::string source = "SecRuleEngine On\nSecAuditEngine Off\nSecAuditLogType " + kind + "\nSecAuditLog " + (root / "index.log").string() + "\nSecAuditLogStorageDir " + (root / "records").string() + "\nSecAuditLogParts AZ\nSecAuditLogRelevantStatus ^418$\n" + action;
                modsecurity::RulesSet rules;
                if (rules.load(source.c_str()) < 0) { std::cerr << rules.getParserError(); return 2; }
                const bool prepared = std::filesystem::exists(root / "index.log");
                modsecurity::Transaction tx(&engine, &rules, nullptr);
                tx.processConnection("192.0.2.1", 1234, "192.0.2.2", 80);
                tx.processURI("/garden", "GET", "1.1");
                tx.processRequestHeaders();
                tx.processRequestBody();
                tx.processResponseHeaders(418, "HTTP/1.1");
                const int returned = tx.processLogging();
                const bool written = std::filesystem::file_size(root / "index.log") > 0;
                std::cout << kind << '\t' << mode << '\t' << variant << '\t' << prepared << '\t' << written << '\t' << returned << '\n';
                if (!prepared || written != (variant == 0 || variant == 2) || returned != 1) return 1;
            }
        }
    }
}

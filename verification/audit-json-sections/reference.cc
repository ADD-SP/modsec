// Local public API projection only. No instrumentation or network.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
int main(int argc, char **argv) {
    if (argc < 2 || argc > 3) return 2;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::string config = "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogFormat JSON\nSecAuditLogParts " + std::string(argv[1]) + "\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n";
    if (rules.load(config.c_str(), "synthetic-garden") < 0) return 3;
    modsecurity::Transaction tx(&engine, &rules, "garden", nullptr);
    tx.processConnection("192.0.2.1",1234,"192.0.2.2",80);
    tx.processURI("/garden","GET","1.1");
    tx.addRequestHeader("Host","basket.invalid");
    tx.setRequestHostName("basket.invalid");
    tx.addRequestHeader("X-Fruit","apple");
    tx.addRequestHeader("X-Fruit","pear");
    tx.addRequestHeader("x-fruit","plum");
    tx.addRequestHeader("X-Note", argc == 3 ? "caf\xc3\xa9\t" : "ripe\"\\");
    tx.processRequestHeaders();
    tx.appendRequestBody((const unsigned char*)"apple",5);
    tx.processRequestBody();
    tx.addResponseHeader("Content-Type","text/plain");
    tx.addResponseHeader("X-Fruit", argc == 3 ? "caf\xc3\xa9\t" : "fig");
    tx.addResponseHeader("X-Fruit","date");
    tx.addResponseHeader("x-fruit","melon");
    tx.processResponseHeaders(200,"1.1");
    tx.appendResponseBody((const unsigned char*)"plum",4);
    tx.processResponseBody();
    tx.processLogging();
    std::cout << tx.toJSON(modsecurity::audit_log::AuditLog::addParts(0, argv[1])) << "\n";
}

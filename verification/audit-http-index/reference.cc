// Synthetic ordinary garden metadata only; no external paths accepted.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <sstream>
#include <cstdlib>
#include <sys/stat.h>
int main() {
  char pattern[] = "/tmp/modsec-native-garden-XXXXXX";
  const char* created = mkdtemp(pattern);
  if (!created) return 2;
  std::filesystem::path root(created);
  modsecurity::ModSecurity engine;
  std::cout << engine.whoAmI() << "\n";
  {
    modsecurity::RulesSet rules;
    std::string config = "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLog " + (root/"index.log").string() + "\nSecAuditLogStorageDir " + (root/"records").string() + "\n";
    std::cout << "CONFIG\n" << config;
    int loaded = rules.load(config.c_str(), "garden");
    std::cout << "LOAD " << loaded << " " << rules.getParserError() << "\n";
    if (loaded < 0) return 3;
    for (const char* id : {"absent", "present"}) {
      modsecurity::Transaction tx(&engine, &rules, id, nullptr);
      std::cout << "TX " << id << " connection=" << tx.processConnection("192.0.2.9",1234,"192.0.2.2",80);
      std::cout << " uri=" << tx.processURI("/orchard?q=pear","PATCH","1.1");
      if (std::string(id) == "present") {
        tx.addRequestHeader("Host", "garden.test");
        tx.addRequestHeader("Referer", "/seed");
        tx.addRequestHeader("User-Agent", "garden agent");
        tx.addRequestHeader("Authorization", "Basic YXBwbGU6cGVhcg==");
      }
      std::cout << " headers=" << tx.processRequestHeaders();
      tx.addResponseHeader("Content-Type", "text/plain");
      std::cout << " response_headers=" << tx.processResponseHeaders(207, "HTTP/1.1");
      std::cout << " body=" << tx.appendResponseBody(reinterpret_cast<const unsigned char*>("pear"), 4);
      std::cout << " logging=" << tx.processLogging() << "\n";
    }
  }
  for (const auto& entry : std::filesystem::recursive_directory_iterator(root)) {
    if (!entry.is_regular_file()) continue;
    std::cout << "FILE " << entry.path().lexically_relative(root).string() << "\n";
    std::ifstream file(entry.path()); std::cout << file.rdbuf() << "END_FILE\n";
  }
  std::filesystem::remove_all(root);
  std::cout << "CLEANED " << !std::filesystem::exists(root) << "\n";
}

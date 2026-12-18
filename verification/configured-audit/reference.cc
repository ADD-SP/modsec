// Inert public API matrix; creates only its own private temporary tree.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <cstdlib>
#include <sys/stat.h>
int main() {
  char pattern[] = "/tmp/modsec-configured-native-XXXXXX";
  const char *created = mkdtemp(pattern);
  if (!created) return 2;
  std::filesystem::path parent(created);
  modsecurity::ModSecurity engine;
  std::cout << engine.whoAmI() << "\n";
  for (const std::string name : {"plain", "repeat", "reopen", "secondary", "secondary-only", "storage-only", "modes", "off", "relevant"}) {
    auto root = parent/name;
    std::filesystem::create_directory(root);
    std::string config = "SecRuleEngine On\nSecAuditEngine " + std::string(name == "off" ? "Off" : name == "relevant" ? "RelevantOnly" : "On") + "\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLogStorageDir " + (root/"records").string() + "\n";
    if (name != "secondary-only" && name != "storage-only") config += "SecAuditLog " + (root/"index.log").string() + "\n";
    if (name == "secondary" || name == "secondary-only") config += "SecAuditLog2 " + (root/"secondary.log").string() + "\n";
    if (name == "modes") config += "SecAuditLogFileMode 0600\nSecAuditLogDirMode 0700\n";
    std::cout << "CASE " << name << "\nCONFIG\n" << config;
    for (int iteration = 0; iteration < (name == "reopen" ? 2 : 1); iteration++) {
      modsecurity::RulesSet rules;
      int loaded = rules.load(config.c_str(), "garden");
      std::cout << "LOAD " << loaded << (rules.getParserError().empty() ? "" : " " + rules.getParserError()) << "\n";
      if (loaded < 0) return 3;
      int count = name == "reopen" ? 1 : 2;
      for (int i = 0; i < count; i++) {
        const char* id = i == 0 || name == "repeat" ? "apple" : "pear";
        modsecurity::Transaction tx(&engine, &rules, id, nullptr);
        std::cout << "TX " << id << " connection=" << tx.processConnection("192.0.2.1",1234,"192.0.2.2",80);
        std::cout << " uri=" << tx.processURI("/garden","GET","1.1");
        std::cout << " headers=" << tx.processRequestHeaders();
        std::cout << " logging=" << tx.processLogging() << "\n";
      }
    }
    for (const auto& entry : std::filesystem::recursive_directory_iterator(root)) {
      struct stat st{};
      if (stat(entry.path().c_str(), &st)) return 4;
      std::cout << "MODE " << entry.path().lexically_relative(root).string() << " " << std::oct << (st.st_mode & 0777) << std::dec << "\n";
      if (!entry.is_regular_file()) continue;
      std::cout << "FILE " << entry.path().lexically_relative(root).string() << "\n";
      std::ifstream file(entry.path()); std::string bytes((std::istreambuf_iterator<char>(file)), {}); std::cout << bytes << "END_FILE\n";
    }
    std::cout << "END_CASE\n";
  }
  std::filesystem::remove_all(parent);
  std::cout << "CLEANED " << !std::filesystem::exists(parent) << "\n";
}

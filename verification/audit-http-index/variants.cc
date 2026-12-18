// Ordinary public-API index variants, isolated synthetic paths only.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <cstdlib>
#include <vector>
struct Case { const char *id; const char *config; const char *media; const char *auth; };
int main() {
  char pattern[] = "/tmp/modsec-http-variants-XXXXXX";
  const char *created = mkdtemp(pattern);
  if (!created) return 2;
  std::filesystem::path root(created);
  modsecurity::ModSecurity engine;
  std::cout << engine.whoAmI() << '\n';
  std::vector<Case> cases = {
    {"off", "SecResponseBodyAccess Off\n", "text/plain", ""},
    {"on", "SecResponseBodyAccess On\n", "text/plain", ""},
    {"partial", "SecResponseBodyAccess On\nSecResponseBodyLimit 2\nSecResponseBodyLimitAction ProcessPartial\n", "text/plain", ""},
    {"reject", "SecResponseBodyAccess On\nSecResponseBodyLimit 2\nSecResponseBodyLimitAction Reject\n", "text/plain", ""},
    {"unselected", "SecResponseBodyMimeType text/plain\n", "image/png", ""},
    {"cleared", "SecResponseBodyMimeTypesClear\n", "image/png", ""},
    {"empty", "", "text/plain", "Basic OnBlYXI="},
    {"invalid", "", "text/plain", "Basic a:bad"},
    {"lower", "", "text/plain", "basic YXBwbGU6cGVhcg=="},
    {"nonutf8", "", "text/plain", "Basic /zpwZWFy"}
  };
  for (auto c : cases) {
    auto path = root/c.id;
    std::filesystem::create_directory(path);
    {
      modsecurity::RulesSet rules;
      std::string config = "SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLog " + (path/"index").string() + "\nSecAuditLogStorageDir " + (path/"records").string() + "\n" + c.config;
      std::cout << "CASE " << c.id << " CONFIG\n" << config;
      int loaded = rules.load(config.c_str(), "variants");
      std::cout << "LOAD " << loaded << " " << rules.getParserError() << '\n';
      if (loaded < 0) return 3;
      modsecurity::Transaction tx(&engine, &rules, c.id, nullptr);
      tx.processConnection("192.0.2.9", 1234, "192.0.2.2", 80);
      tx.processURI("/variants", "PUT", "1.0");
      if (*c.auth) tx.addRequestHeader("Authorization", c.auth);
      tx.processRequestHeaders();
      tx.addResponseHeader("Content-Type", c.media);
      tx.processResponseHeaders(209, "HTTP/1.0");
      std::cout << "APPEND " << tx.appendResponseBody(reinterpret_cast<const unsigned char*>("pear"), 4) << '\n';
      tx.processResponseBody();
      tx.processLogging();
    }
    std::cout << "INDEX ";
    std::ifstream file(path/"index");
    std::cout << file.rdbuf();
  }
  std::filesystem::remove_all(root);
}

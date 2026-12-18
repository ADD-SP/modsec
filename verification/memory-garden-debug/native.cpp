#include <iostream>
#include <fstream>
#include <sstream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/debug_log.h>
#include <modsecurity/rule_message.h>
class MemoryLog final : public modsecurity::debug_log::DebugLog {
 public:
  std::ostringstream records;
  int getDebugLogLevel() override { return 9; }
  void write(int level, const std::string &msg) override {
    records << level << "|load|" << msg << '\n';
  }
  void write(int level, const std::string &id, const std::string &uri,
             const std::string &msg) override {
    records << level << '|' << id << '|' << uri << '|' << msg << '\n';
  }
};
struct Context { MemoryLog *sink; std::string id; };
void server_message(void *data, const void *message) {
  auto *context = static_cast<Context *>(data);
  const auto *record = static_cast<const modsecurity::RuleMessage *>(message);
  context->sink->records << "SERVER|" << context->id << "|" << record->m_message << '\n';
}
int main(int argc, char **argv) {
  if (argc != 2) return 2;
  std::ifstream file(argv[1]);
  if (!file) return 2;
  std::ostringstream input; input << file.rdbuf();
  modsecurity::ModSecurity version;
  std::cout << version.whoAmI() << '\n';
  for (int level : {-1, 0, 4, 9}) {
    auto *sink = new MemoryLog;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(server_message, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules(sink);
    std::string source = input.str();
    if (level >= 0) source = "SecDebugLogLevel " + std::to_string(level) + "\n" + source;
    int loaded = rules.load(source.c_str(), "garden");
    std::cout << "LEVEL " << level << " LOAD " << loaded << '\n';
    if (loaded < 0) return 3;
    sink->records.str("");
    int ordinal = 0;
    for (const char *method : {"GET", "POST", "GET"}) {
      std::string id = "garden-" + std::to_string(++ordinal);
      Context context{sink, id};
      modsecurity::Transaction tx(&engine, &rules, id.c_str(), &context);
      std::cout << "TX " << id << ' ' << method << '\n';
      tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
      tx.processURI("/garden/pear", method, "1.1");
      tx.addRequestHeader("Host", "garden.test");
      std::cout << "HEADERS " << tx.processRequestHeaders() << '\n';
      std::cout << "BODY " << tx.processRequestBody() << '\n';
      std::cout << "LOGGING " << tx.processLogging() << '\n';
      std::cout << sink->records.str(); sink->records.str("");
    }
  }
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
static std::string read(const std::string& path) {
  std::ifstream f(path, std::ios::binary);
  if (!f) throw std::runtime_error("cannot open " + path);
  std::ostringstream o; o << f.rdbuf(); return o.str();
}
static void host(modsecurity::Transaction& tx, const char *stage, int rc) {
  modsecurity::ModSecurityIntervention i{};
  modsecurity::intervention::clean(&i);
  bool present=tx.intervention(&i);
  std::cout << "HOST stage=" << stage << " rc=" << rc << " intervention=" << present
    << " status=" << i.status << " disruptive=" << i.disruptive
    << " pause=" << i.pause << " url=" << std::quoted(i.url?i.url:"")
    << " log=" << std::quoted(i.log?i.log:"") << "\n";
  modsecurity::intervention::free(&i);
}
int main(int argc, char**argv) {
  if(argc!=3) {std::cerr << "usage: native CONFIG INPUT_DIRECTORY\n"; return 2;}
  modsecurity::ModSecurity m;
  std::cout << "VERSION " << m.whoAmI() << "\n";
  modsecurity::RulesSet rules;
  int loaded=rules.loadFromUri(argv[1]);
  std::cout << "LOAD " << loaded << " errors=" << std::quoted(rules.getParserError()) << "\n";
  if(loaded<0) return 3;
  struct Case {const char *name; const char *file; const char *type;};
  const Case cases[]={
    {"below","below.json","application/json"},
    {"equal","equal.json","application/json"},
    {"over","over.json","application/json"},
    {"fresh_equal","equal.json","application/json"},
    {"plain_over","over.json","text/plain"},
    {"fresh_below","below.json","application/json"}
  };
  for (auto c:cases) {
    auto body=read(std::string(argv[2])+"/"+c.file);
    std::cout << "CASE " << c.name << " bytes=" << body.size()
      << " type=" << c.type << " body=" << std::quoted(body) << "\n";
    modsecurity::Transaction tx(&m,&rules,nullptr);
    host(tx,"connection",tx.processConnection("127.0.0.1",12345,"127.0.0.1",80));
    host(tx,"uri",tx.processURI("/fruit?q=plum","POST","1.1"));
    host(tx,"header_content_type",tx.addRequestHeader("Content-Type",c.type));
    host(tx,"header_content_length",tx.addRequestHeader("Content-Length",std::to_string(body.size())));
    host(tx,"request_headers",tx.processRequestHeaders());
    host(tx,"append_request_body",tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()));
    host(tx,"request_body",tx.processRequestBody());
    host(tx,"response_headers",tx.processResponseHeaders(200,"HTTP/1.1"));
    host(tx,"response_body",tx.processResponseBody());
    host(tx,"logging",tx.processLogging());
    for(const auto& rm:tx.m_rulesMessages)
      std::cout << "MESSAGE id=" << rm.m_rule.m_ruleId << " phase=" << rm.getPhase()
        << " msg=" << std::quoted(rm.m_message) << " data=" << std::quoted(rm.m_data) << "\n";
    std::cout << "END " << c.name << "\n";
  }
}

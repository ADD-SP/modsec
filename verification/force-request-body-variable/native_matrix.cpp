// Public-API control matrix for ModSecurity v3.0.17. See README.md for command.
#include <iostream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"

static void run(modsecurity::ModSecurity& ms, const std::string& label,
                const std::string& control,
                const std::string& body) {
  modsecurity::RulesSet rules;
  std::string source = "SecRuleEngine On\n" + control +
      "SecRule REQUEST_BODY \"@contains apple\" \"id:3,phase:2,deny,status:418\"\n";
  const int loaded = rules.load(source.c_str());
  std::cout << label << " load=" << loaded;
  if (loaded < 0) { std::cout << " error=" << rules.getParserError() << "\n"; return; }
  modsecurity::Transaction tx(&ms, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/fruit", "POST", "1.1");
  tx.addRequestHeader("Host", "localhost");
  tx.addRequestHeader("Content-Type", "text/plain");
  const int phase1 = tx.processRequestHeaders();
  std::cout << " phase1=" << phase1;
  tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()), body.size());
  const int phase2 = tx.processRequestBody();
  modsecurity::ModSecurityIntervention intervention{};
  const bool intervened = tx.intervention(&intervention);
  std::cout << " phase2=" << phase2 << " intervention=" << intervened;
  if (intervened) std::cout << " status=" << intervention.status;
  std::cout << "\n";
  modsecurity::msc_intervention_cleanup(&intervention);
}

static void run_later_control(modsecurity::ModSecurity& ms,
                              const std::string& label,
                              const std::string& control,
                              const std::string& body, bool append) {
  modsecurity::RulesSet rules;
  const std::string source =
      "SecRuleEngine On\nSecRule REQUEST_BODY \"@contains apple\" "
      "\"id:30,phase:2,pass\"\n" + control +
      "SecRule REQUEST_BODY \"@contains apple\" "
      "\"id:31,phase:2,deny,status:418\"\n";
  const int loaded = rules.load(source.c_str());
  std::cout << label << " load=" << loaded;
  if (loaded < 0) {
    std::cout << " error=" << rules.getParserError() << "\n";
    return;
  }
  modsecurity::Transaction tx(&ms, &rules, nullptr);
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/fruit", "POST", "1.1");
  tx.addRequestHeader("Host", "localhost");
  tx.addRequestHeader("Content-Type", "text/plain");
  const int phase1 = tx.processRequestHeaders();
  if (append) {
    tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),
                         body.size());
  }
  const int phase2 = tx.processRequestBody();
  modsecurity::ModSecurityIntervention intervention{};
  const bool intervened = tx.intervention(&intervention);
  std::cout << " phase1=" << phase1 << " phase2=" << phase2
            << " body=" << (append ? (body.empty() ? "empty" : "present")
                                    : "absent")
            << " intervention=" << intervened;
  if (intervened) std::cout << " status=" << intervention.status;
  std::cout << "\n";
  modsecurity::msc_intervention_cleanup(&intervention);
}

// Compare the host-visible bytes/length with two rule-visible interpretations:
// scalar REQUEST_BODY and URLENCODED ARGS. This separates raw buffering from
// processor parsing and request-body access policy without depending on logs.
static void run_visibility(modsecurity::ModSecurity& ms, const std::string& label,
                           const std::string& access,
                           const std::string& content_type,
                           const std::string& ctl, const std::string& variable) {
  modsecurity::RulesSet rules;
  const bool raw_body = variable == "REQUEST_BODY";
  const std::string source = "SecRuleEngine On\n" + access + ctl +
      (raw_body
          ? "SecRule REQUEST_BODY \"@contains fruit=apple\" \"id:61,phase:2,deny,status:418\"\n"
          : "SecRule ARGS:fruit \"@streq apple\" \"id:62,phase:2,deny,status:419\"\n");
  const int loaded = rules.load(source.c_str());
  std::cout << label << " load=" << loaded;
  if (loaded < 0) { std::cout << " error=" << rules.getParserError() << "\n"; return; }
  modsecurity::Transaction tx(&ms, &rules, nullptr);
  const std::string raw = "fruit=apple";
  tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
  tx.processURI("/fruit", "POST", "1.1");
  tx.addRequestHeader("Host", "localhost");
  tx.addRequestHeader("Content-Type", content_type);
  const int headers = tx.processRequestHeaders();
  const int appended = tx.appendRequestBody(
      reinterpret_cast<const unsigned char*>(raw.data()), raw.size());
  const size_t host_length = tx.getRequestBodyLength();
  const int body = tx.processRequestBody();
  modsecurity::ModSecurityIntervention intervention{};
  const bool intervened = tx.intervention(&intervention);
  std::cout << " phase1=" << headers << " append=" << appended
            << " host-bytes=" << host_length << " phase2=" << body
            << " intervention=" << intervened;
  if (intervened) std::cout << " status=" << intervention.status;
  std::cout << "\n";
  modsecurity::msc_intervention_cleanup(&intervention);
}

int main() {
  modsecurity::ModSecurity ms;
  ms.setConnectorInformation("local harmless control matrix");
  run(ms, "on+apple", "SecAction \"id:1,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n", "red apple");
  run(ms, "off-action+apple", "SecAction \"id:7,phase:1,pass,ctl:forceRequestBodyVariable=off\"\n", "red apple");
  run(ms, "on-rule+apple", "SecRule REQUEST_METHOD \"@streq POST\" \"id:8,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n", "red apple");
  run(ms, "off+apple", "SecRule REQUEST_METHOD \"@streq POST\" \"id:2,phase:1,pass,ctl:forceRequestBodyVariable=off\"\n", "red apple");
  run(ms, "nonmatching-rule+apple", "SecRule REQUEST_METHOD \"@streq GET\" \"id:10,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n", "red apple");
  run(ms, "omitted+apple", "", "red apple");
  run(ms, "ordinary-label", "", "red pear");
  run_later_control(ms, "phase2-control+apple", "SecAction \"id:4,phase:2,pass,ctl:forceRequestBodyVariable=on\"\n", "red apple", true);
  run_later_control(ms, "empty-body", "SecAction \"id:5,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n", "", true);
  run_later_control(ms, "absent-body", "SecAction \"id:6,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n", "", false);
  for (const char* policy_value : {"SecRequestBodyAccess On\n", "SecRequestBodyAccess Off\n"}) {
    const std::string policy(policy_value);
    for (const char* type_value : {"text/plain", "application/x-www-form-urlencoded"}) {
      const std::string type(type_value);
      const std::string suffix = (policy.find("Off") != std::string::npos ? "access-off" : "access-on") +
          std::string(type == "text/plain" ? "+plain" : "+urlencoded");
      for (const char* variable : {"REQUEST_BODY", "ARGS:fruit"}) {
        const std::string case_label = suffix + "+" + variable;
        run_visibility(ms, case_label + "+on", policy, type,
            "SecAction \"id:63,phase:1,pass,ctl:forceRequestBodyVariable=on\"\n", variable);
        run_visibility(ms, case_label + "+off", policy, type,
            "SecAction \"id:64,phase:1,pass,ctl:forceRequestBodyVariable=off\"\n", variable);
        run_visibility(ms, case_label + "+omitted", policy, type, "", variable);
      }
    }
  }
  modsecurity::RulesSet invalid;
  std::cout << "invalid-load=" << invalid.load("SecRuleEngine On\nSecAction \"id:9,phase:1,pass,ctl:forceRequestBodyVariable=perhaps\"\n") << "\n";
  return 0;
}

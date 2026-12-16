#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <vector>
using namespace modsecurity;
void readback(Transaction& tx, const std::string& phase) {
    for (auto name : {"ARGS", "ARGS_GET", "ARGS_POST"}) {
        auto& col = std::string(name) == "ARGS" ? tx.m_variableArgs :
            std::string(name) == "ARGS_GET" ? tx.m_variableArgsGet : tx.m_variableArgsPost;
        for (auto key : {"fruit", "empty", "missing"}) {
            std::vector<const VariableValue*> vals;
            col.resolve(key, &vals);
            std::cout << "READ " << phase << " " << name << ":" << key << " count=" << vals.size();
            for (auto v : vals) {
                std::cout << " " << std::quoted(v->getValue());
                delete v;
            }
            std::cout << "\n";
        }
    }
}
int main() {
    ModSecurity ms;
    std::cout << "RUNTIME " << ms.whoAmI() << "\n";
    RulesSet rules;
    std::ostringstream cfg;
    cfg << "SecRuleEngine On\nSecRequestBodyAccess On\nSecResponseBodyAccess On\nSecAuditEngine Off\n";
    for (int p=1; p<=5; ++p) {
        int id=183500+p*100;
        cfg << "SecAction \"id:" << id << ",phase:" << p
            << ",pass,log,msg:'fruit-macro',logdata:'A=%{ARGS:fruit};P=%{ARGS_POST:fruit};E=%{ARGS_POST:empty};H=%{REQUEST_HEADERS:Host}'\"\n";
        for (auto collection : {"ARGS", "ARGS_POST"}) {
            for (auto fruit : {"pear", "plum", "apple"}) {
                cfg << "SecRule " << collection << ":fruit \"@streq " << fruit
                    << "\" \"id:" << ++id << ",phase:" << p
                    << ",pass,log,msg:'" << collection << "-" << fruit
                    << "',logdata:'%{MATCHED_VAR_NAME}=%{MATCHED_VAR}'\"\n";
            }
        }
        cfg << "SecRule &ARGS_POST:empty \"@eq 1\" \"id:" << ++id << ",phase:" << p
            << ",pass,log,msg:'present-empty',logdata:'%{ARGS_POST:empty}'\"\n";
    }
    std::ofstream("rules.conf") << cfg.str();
    int loaded=rules.load(cfg.str().c_str());
    std::cout << "LOAD " << loaded << "\n";
    if (loaded < 0) { std::cerr << rules.getParserError(); return 1; }
    struct Fixture { const char* label; const char* method; const char* uri; const char* body; const char* host; };
    std::vector<Fixture> fixtures {
        {"post-mixed","POST","/fruit?fruit=pear","fruit=plum&fruit=apple&empty=","pear.local"},
        {"get-mixed","GET","/fruit?fruit=pear","fruit=plum&fruit=apple&empty=","plum.local"},
        {"post-body","POST","/fruit","fruit=plum&fruit=apple&empty=","apple.local"},
        {"post-empty","POST","/fruit?fruit=pear","","pear.local"},
        {"get-query-repeat","GET","/fruit?fruit=pear&fruit=plum&empty=","","plum.local"},
        {"fresh-empty","GET","/fruit","","apple.local"}
    };
    std::ofstream inputs("fixtures.tsv");
    for (const auto& f : fixtures) {
        inputs << f.label << "\t" << f.method << "\t" << f.uri << "\t" << f.body << "\t" << f.host << "\n";
        std::cout << "CASE " << f.label << " method=" << f.method << " uri=" << std::quoted(f.uri)
                  << " body=" << std::quoted(f.body) << " host=" << f.host << "\n";
        Transaction tx(&ms, &rules, nullptr);
        std::cout << "RET connection=" << tx.processConnection("127.0.0.1",12345,"127.0.0.1",80) << "\n";
        std::cout << "RET uri=" << tx.processURI(f.uri,f.method,"1.1") << "\n";
        std::cout << "RET host=" << tx.addRequestHeader("Host",f.host)
            << " content_type=" << tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded")
            << " content_length=" << tx.addRequestHeader("Content-Length",std::to_string(std::string(f.body).size())) << "\n";
        std::cout << "RET phase1=" << tx.processRequestHeaders() << "\n";
        readback(tx,"1");
        std::cout << "RET append=" << tx.appendRequestBody(reinterpret_cast<const unsigned char*>(f.body),std::string(f.body).size()) << "\n";
        std::cout << "RET phase2=" << tx.processRequestBody() << "\n";
        readback(tx,"2");
        std::cout << "RET phase3=" << tx.processResponseHeaders(200,"HTTP/1.1") << "\n";
        readback(tx,"3");
        std::cout << "RET phase4=" << tx.processResponseBody() << "\n";
        readback(tx,"4");
        std::cout << "RET phase5=" << tx.processLogging() << "\n";
        readback(tx,"5");
        for (const auto& rm : tx.m_rulesMessages)
            std::cout << "MESSAGE phase=" << rm.getPhase() << " id=" << rm.m_rule.m_ruleId
                << " msg=" << std::quoted(rm.m_message) << " data=" << std::quoted(rm.m_data) << "\n";
    }
}

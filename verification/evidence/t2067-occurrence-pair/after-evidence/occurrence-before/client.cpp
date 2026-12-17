#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <memory>
#include <sstream>
#include <vector>

int main(int argc, char** argv) {
    modsecurity::ModSecurity engine;
    std::cout << "VERSION\t" << engine.whoAmI() << "\n";
    std::vector<std::unique_ptr<modsecurity::RulesSet>> sets;
    for (unsigned g=0; g<2; ++g) {
        auto rules=std::make_unique<modsecurity::RulesSet>();
        for (int i=1; i<argc; ++i) {
            std::ifstream file(argv[i]);
            if (!file) return 2;
            std::ostringstream text; text << file.rdbuf();
            int result=rules->load(text.str().c_str(), argv[i]);
            std::cout << "UNIT\t" << g << "\t" << argv[i] << "\t" << result << "\n";
            if (result<0) {
                std::cout << "LOAD\t" << g << "\tERR\t" << rules->getParserError() << "\n";
                return 0;
            }
        }
        std::cout << "LOAD\t" << g << "\tOK\n";
        sets.push_back(std::move(rules));
    }
    const char* methods[]={"PUT","GET","PUT","PUT"};
    const char* uris[]={"/orchard","/orchard","/basket","/orchard"};
    for (unsigned g=0; g<2; ++g) for (unsigned t=0; t<4; ++t) {
        modsecurity::Transaction tx(&engine,sets[g].get(),nullptr);
        std::cout << "INPUT\t" << g << "\t" << t << "\t" << methods[t] << "\t" << uris[t] << "\n";
        std::cout << "CONNECTION\t" << tx.processConnection("127.0.0.1",14567,"127.0.0.1",80) << "\n";
        std::cout << "URI\t" << tx.processURI(uris[t],methods[t],"1.1") << "\n";
        tx.addRequestHeader("Host","fruit.invalid");
        tx.addRequestHeader("Content-Length","0");
        std::cout << "PHASE\t" << g << "\t" << t << "\t1\t" << tx.processRequestHeaders() << "\n";
        tx.appendRequestBody(reinterpret_cast<const unsigned char*>(""),0);
        std::cout << "PHASE\t" << g << "\t" << t << "\t2\t" << tx.processRequestBody() << "\n";
        tx.addResponseHeader("Content-Type","text/plain");
        tx.addResponseHeader("Content-Length","0");
        std::cout << "PHASE\t" << g << "\t" << t << "\t3\t" << tx.processResponseHeaders(200,"HTTP/1.1") << "\n";
        tx.appendResponseBody(reinterpret_cast<const unsigned char*>(""),0);
        std::cout << "PHASE\t" << g << "\t" << t << "\t4\t" << tx.processResponseBody() << "\n";
        std::cout << "PHASE\t" << g << "\t" << t << "\t5\t" << tx.processLogging() << "\n";
        unsigned i=0;
        for (const auto& message:tx.m_rulesMessages) {
            std::cout << "MSG\t" << g << "\t" << t << "\t" << i << "\t" << message.m_rule.m_ruleId << "\t" << message.m_message << "\t" << message.m_data << "\t" << message.m_rule.getPhase()-1 << "\t" << message.m_rule.getFileName() << ":" << message.m_rule.getLineNumber() << "\n";
            std::cout << "TAGS\t" << g << "\t" << t << "\t" << i << "\t";
            bool first=true;
            for (const auto& tag:message.m_tags) {if (!first) std::cout << "\t"; std::cout << tag; first=false;}
            std::cout << "\nDISRUPTIVE\t" << g << "\t" << t << "\t" << i << "\t" << message.m_isDisruptive << "\n";
            std::cout << "RAWLOG\t" << message.log() << "\n";
            ++i;
        }
    }
}

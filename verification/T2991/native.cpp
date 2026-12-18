#include <modsecurity/rule_message.h>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <cstdlib>
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    modsecurity::ModSecurity ms;
    modsecurity::RulesSet rules;
    int loaded = rules.loadFromUri(argv[1]);
    std::cout << "version=" << ms.whoAmI() << " load=" << loaded
              << " error=" << rules.getParserError() << "\n";
    if (loaded < 0) return 1;
    std::cout << "no_files_set=" << rules.m_requestBodyNoFilesLimit.m_set
              << " no_files=" << rules.m_requestBodyNoFilesLimit.m_value << "\n";
    std::ifstream in(argv[2], std::ios::binary);
    std::string body((std::istreambuf_iterator<char>(in)), {});
    modsecurity::Transaction tx(&ms, &rules, nullptr);
    std::cout << "uri=" << tx.processURI("/fruit", "POST", "1.1")
              << " header=" << tx.addRequestHeader("Content-Type", argv[3])
              << " phase1=" << tx.processRequestHeaders()
              << " append=" << tx.appendRequestBody((const unsigned char*)body.data(), body.size())
              << " phase2=" << tx.processRequestBody() << "\n";
    std::cout << "error=" << tx.m_variableReqbodyError.m_value
              << " inbound=" << tx.m_variableInboundDataError.m_value
              << " processor_error=" << tx.m_variableReqbodyProcessorError.m_value
              << " message=" << tx.m_variableReqbodyErrorMsg.m_value << "\n";
    for (const auto &message : tx.m_rulesMessages)
        std::cout << "rule=" << message.m_message << " data=" << message.m_data << "\n";
    modsecurity::ModSecurityIntervention it{};
    bool intervention = tx.intervention(&it);
    std::cout << "intervention=" << intervention << " status=" << it.status << "\n";
    if (it.log) { std::cout << "log=" << it.log << "\n"; free(it.log); }
    if (it.url) free(it.url);
}

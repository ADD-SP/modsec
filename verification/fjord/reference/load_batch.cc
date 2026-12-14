// Batch public-API rule and transaction probe. Each record is four
// big-endian length-prefixed UTF-8 strings: SecLang, method, URI.
#include <cstdint>
#include <cstdlib>
#include <fcntl.h>
#include <iostream>
#include <memory>
#include <string>
#include <vector>
#include <unistd.h>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/rule_message.h"
#include "modsecurity/transaction.h"

static std::vector<std::string> logged;
static void server_log(void *, const void *message) {
    if (message) logged.emplace_back(std::to_string(static_cast<const modsecurity::RuleMessage *>(message)->m_rule.m_ruleId));
}
static bool field(std::string &s) {
    unsigned char h[8]; std::cin.read(reinterpret_cast<char *>(h), 8);
    if (std::cin.gcount() == 0) return false;
    if (std::cin.gcount() != 8) std::exit(2);
    std::uint64_t n=0; for (auto c:h) n=(n<<8)|c;
    if(n>16*1024*1024) std::exit(2);
    s.resize(static_cast<std::size_t>(n)); std::cin.read(s.data(), static_cast<std::streamsize>(n));
    if(static_cast<std::uint64_t>(std::cin.gcount())!=n) std::exit(2);
    return true;
}
int main() {
    // Keep protocol frames on the original stdout descriptor. ModSecurity's
    // raw diagnostics (including writes bypassing the callback) go elsewhere.
    const int protocol_fd = dup(STDOUT_FILENO);
    if (protocol_fd < 0) return 2;
    const char *diagnostics = std::getenv("FJORD_REFERENCE_DIAGNOSTICS");
    if (diagnostics != nullptr) {
        const int log_fd = open(diagnostics, O_WRONLY | O_CREAT | O_APPEND, 0600);
        if (log_fd < 0 || dup2(log_fd, STDOUT_FILENO) < 0 || dup2(log_fd, STDERR_FILENO) < 0) return 2;
        close(log_fd);
    } else if (dup2(STDERR_FILENO, STDOUT_FILENO) < 0) {
        return 2;
    }
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(server_log, modsecurity::RuleMessageLogProperty);
    for (;;) {
        std::string ticket, source, method, uri;
        if (!field(ticket)) break;
        if (!field(source)) return 2;
        if (!field(method) || !field(uri)) return 2;
        modsecurity::RulesSet rules;
        int errors=rules.load(source.c_str());
        logged.clear();
        bool intervention=false; int status=0;
        if(errors>=0) {
            auto tx=std::make_unique<modsecurity::Transaction>(&engine,&rules,nullptr);
            tx->processConnection("127.0.0.1",12345,"127.0.0.1",80);
            tx->processURI(uri.c_str(),method.c_str(),"1.1");
            tx->processRequestHeaders(); tx->processRequestBody();
            modsecurity::ModSecurityIntervention i{};
            intervention=tx->intervention(&i); if(intervention) status=i.status;
            if(i.url) free(i.url);
            if(i.log) free(i.log);
            tx->processLogging();
        }
        std::string frame = errors >= 0 ? "ACCEPT\t" : "REJECT\t";
        frame += ticket;
        frame += '\t';
        for (std::size_t i = 0; i < logged.size(); ++i) {
            if (i) frame += ',';
            frame += logged[i];
        }
        frame += '\t';
        frame += std::to_string(intervention ? status : 0);
        frame += '\n';
        if (write(protocol_fd, frame.data(), frame.size()) != static_cast<ssize_t>(frame.size())) return 2;
    }
}

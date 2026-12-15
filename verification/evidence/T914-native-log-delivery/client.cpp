#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
struct Entry {int64_t id; std::string msg,data; bool disruptive; bool same_tx;};
struct Sink {const modsecurity::Transaction *tx=nullptr; std::vector<Entry> entries;};
static void log_callback(void *opaque, const void *payload) {
    auto &sink=*static_cast<Sink*>(opaque);
    const auto &rm=*static_cast<const modsecurity::RuleMessage*>(payload);
    sink.entries.push_back({rm.m_rule.m_ruleId,rm.m_message,rm.m_data,rm.m_isDisruptive,&rm.m_transaction==sink.tx});
}
static void dump(const char *channel, const Entry &e) {
    std::cout << channel << " id=" << e.id << " msg=" << std::quoted(e.msg)
      << " data=" << std::quoted(e.data) << " disruptive=" << e.disruptive
      << " same_tx=" << e.same_tx << "\n";
}
int main(int argc,char **argv) {
    if(argc!=2) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log_callback,modsecurity::RuleMessageLogProperty);
    std::cout << "runtime=" << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded=rules.loadFromUri(argv[1]);
    std::cout << "fixture=" << argv[1] << " load=" << loaded << "\n";
    if(loaded<0) { std::cout << rules.getParserError() << "\n"; return 3;}
    for (const auto &method: {"POST","GET"}) {
        Sink sink;
        modsecurity::Transaction tx(&engine,&rules,&sink); sink.tx=&tx;
        std::cout << "transaction method=" << method << " uri=/apple\n";
        int connection=tx.processConnection("127.0.0.1",10000,"127.0.0.1",80);
        int uri=tx.processURI("/apple",method,"1.1");
        tx.addRequestHeader("Host","fruit.invalid");
        int headers=tx.processRequestHeaders();
        std::cout << "returns connection=" << connection << " uri=" << uri << " headers=" << headers
          << " callbacks_before_intervention=" << sink.entries.size() << " retained=" << tx.m_rulesMessages.size() << "\n";
        for(const auto &e:sink.entries) dump("callback",e);
        for(const auto &rm:tx.m_rulesMessages) dump("retained",{rm.m_rule.m_ruleId,rm.m_message,rm.m_data,rm.m_isDisruptive,&rm.m_transaction==&tx});
        modsecurity::ModSecurityIntervention iv; modsecurity::intervention::clean(&iv);
        bool active=tx.intervention(&iv);
        std::cout << "intervention active=" << active << " status=" << iv.status << " disruptive=" << iv.disruptive
          << " pause=" << iv.pause << " url_present=" << (iv.url!=nullptr) << " log_present=" << (iv.log!=nullptr)
          << " log=" << std::quoted(iv.log ? iv.log : "") << "\n";
        modsecurity::intervention::free(&iv);
        auto before=sink.entries.size();
        int logging=tx.processLogging();
        std::cout << "logging_return=" << logging << " callbacks_added=" << sink.entries.size()-before
          << " retained_after_logging=" << tx.m_rulesMessages.size() << "\n";
    }
}

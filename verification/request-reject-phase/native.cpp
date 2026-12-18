#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <chrono>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <string>
#include <vector>
using Clock = std::chrono::steady_clock;
struct Context {std::string name; std::string stage; size_t logs = 0;};
static void logcb(void *opaque, const void *message) {
    auto &c = *static_cast<Context *>(opaque);
    ++c.logs;
    std::cout << "LOG case=" << c.name << " stage=" << c.stage << " text="
              << std::quoted(static_cast<const char *>(message)) << "\n";
}
static void state(modsecurity::Transaction &t, Context &c) {
    modsecurity::ModSecurityIntervention it;
    modsecurity::intervention::clean(&it);
    bool active = t.intervention(&it);
    std::cout << "STATE case=" << c.name << " stage=" << c.stage
        << " body_length=" << t.getRequestBodyLength()
        << " logs=" << c.logs << " intervention=" << active
        << " status=" << it.status << " disruptive=" << it.disruptive
        << " pause=" << it.pause << " url=" << std::quoted(it.url ? it.url : "")
        << " log=" << std::quoted(it.log ? it.log : "") << "\n";
    modsecurity::intervention::free(&it);
}
template<class F> static void step(modsecurity::Transaction &t, Context &c,
                                  const std::string &name, F f) {
    c.stage = name;
    auto start = Clock::now();
    int result = f();
    auto ns = std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now() - start).count();
    std::cout << "CALL case=" << c.name << " stage=" << name << " result=" << result
              << " elapsed_ns=" << ns << "\n";
    state(t,c);
}
struct Fixture {std::string name; std::vector<std::string> pieces;};
int main(int argc, char **argv) {
    if (argc != 3) return 2;
    std::ifstream input(argv[1]);
    std::string config((std::istreambuf_iterator<char>(input)), {});
    if (!input && config.empty()) return 2;
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(logcb, modsecurity::TextLogProperty);
    std::cout << "RUNTIME " << engine.whoAmI() << "\n";
    modsecurity::RulesSet rules;
    int loaded = rules.load(config.c_str());
    std::cout << "LOAD config=" << argv[1] << " result=" << loaded
              << " error=" << std::quoted(rules.getParserError()) << "\n";
    if (loaded < 0) return 3;
    std::vector<Fixture> fixtures = {
        {"whole", {"banana"}}, {"split", {"ba","na","na"}},
        {"split-empty", {"ba","","nana"}}, {"empty-only", {""}},
        {"absent", {}}, {"boundary-whole", {"bananaaa"}},
        {"boundary-split", {"bana","naaa"}},
        {"beyond-whole", {"bananaaaa"}}, {"beyond-split", {"bana","naaaa"}},
        {"beyond-after-boundary", {"bananaaa","a"}}, {"fresh-whole", {"banana"}}
    };
    std::ofstream manifest(argv[2]);
    for (auto &fixture : fixtures) {
        manifest << fixture.name << ":";
        for (auto &p : fixture.pieces) manifest << " " << std::quoted(p);
        manifest << "\n";
        Context c{fixture.name, "construct", 0};
        modsecurity::Transaction t(&engine, &rules, &c);
        state(t,c);
        step(t,c,"connection",[&] {return t.processConnection("127.0.0.1",12345,"127.0.0.1",8080);});
        step(t,c,"uri",[&] {return t.processURI("/fruit","POST","1.1");});
        step(t,c,"header-host",[&] {return t.addRequestHeader("Host","fruit.invalid");});
        step(t,c,"header-content-type",[&] {return t.addRequestHeader("Content-Type","text/plain");});
        step(t,c,"phase1",[&] {return t.processRequestHeaders();});
        size_t i = 0;
        for (auto &p : fixture.pieces) {
            std::cout << "PIECE case=" << c.name << " index=" << i
                      << " bytes=" << p.size() << " text=" << std::quoted(p) << "\n";
            step(t,c,"append-"+std::to_string(i++),[&] {
                return t.appendRequestBody(reinterpret_cast<const unsigned char *>(p.data()),p.size());
            });
        }
        step(t,c,"phase2",[&] {return t.processRequestBody();});
        step(t,c,"phase3",[&] {return t.processResponseHeaders(200,"HTTP/1.1");});
        step(t,c,"logging",[&] {return t.processLogging();});
    }
}

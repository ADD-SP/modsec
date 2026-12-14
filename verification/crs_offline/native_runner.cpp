#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>
#include <cstdint>

// Binary stdin protocol: MRQ1, then length-prefixed method, URI, HTTP version,
// u32 header count and ordered length-prefixed name/value pairs, then body.
static bool readU32(uint32_t &n) { unsigned char b[4]; if (!std::cin.read(reinterpret_cast<char*>(b),4)) return false; n=(uint32_t(b[0])<<24)|(uint32_t(b[1])<<16)|(uint32_t(b[2])<<8)|b[3]; return true; }
static bool readBytes(std::string &s) { uint32_t n; if (!readU32(n)) return false; s.resize(n); return n == 0 || bool(std::cin.read(s.data(), n)); }
int main(int argc, char **argv) {
    if (argc != 2) { std::cerr << "usage: native_runner RULES_FILE (binary request on stdin)\n"; return 2; }
    modsecurity::ModSecurity engine; engine.setConnectorInformation("crs-offline-verification/0.2");
    modsecurity::RulesSet rules; int loaded=rules.loadFromUri(argv[1]); std::cout << "load\t" << loaded << "\n";
    if (loaded < 0) { std::cerr << "profile_load_failed\t" << rules.m_parserError.str() << "\n"; return 1; }
    char magic[4]; std::string method,uri,version;
    if (!std::cin.read(magic,4) || std::string(magic,4)!="MRQ1" || !readBytes(method) || !readBytes(uri) || !readBytes(version)) { std::cerr << "invalid_frame\n"; return 2; }
    uint32_t count; if (!readU32(count) || count>100000) { std::cerr << "invalid_header_count\n"; return 2; }
    modsecurity::Transaction tx(&engine,&rules,nullptr); int rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
    if (rc>=0) rc=tx.processURI(uri.c_str(),method.c_str(),version.c_str());
    for(uint32_t i=0;rc>=0 && i<count;i++) { std::string k,v; if(!readBytes(k)||!readBytes(v)){std::cerr<<"truncated_header\n";return 2;} rc=tx.addRequestHeader(reinterpret_cast<const unsigned char*>(k.data()),k.size(),reinterpret_cast<const unsigned char*>(v.data()),v.size()); }
    std::string body; if(!readBytes(body)){std::cerr<<"truncated_body\n";return 2;}
    if(rc>=0) rc=tx.processRequestHeaders();
    if(rc>=0 && !body.empty()) rc=tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
    if(rc>=0 && !body.empty()) rc=tx.processRequestBody();
    modsecurity::ModSecurityIntervention intervention{}; bool disrupted=tx.intervention(&intervention);
    std::cout << "request\t" << rc << "\tintervention=" << disrupted << "\tstatus=" << (disrupted?intervention.status:0) << "\n";
    for(const auto &m:tx.m_rulesMessages) std::cout << "rule\t" << m.m_rule.m_ruleId << "\tphase=" << m.getPhase() << "\n";
    tx.processLogging(); return rc<0?1:0;
}

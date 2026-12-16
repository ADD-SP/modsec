#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <iterator>
#include <string>
static std::string read(const char* p) { std::ifstream f(p); return std::string(std::istreambuf_iterator<char>(f),{}); }
static void dump(modsecurity::Transaction& t, const char* phase) {
 std::cout << "STATE " << phase;
 auto show=[](const char* n, modsecurity::AnchoredVariable& v) {
   std::vector<const modsecurity::VariableValue*> vals;
   v.evaluate(&vals);
   std::cout << " " << n << ".count=" << vals.size() << " " << n << ".value=" << std::quoted(v.m_value);
   for(auto* x: vals) delete x;
 };
 show("processor_msg",t.m_variableReqbodyProcessorErrorMsg);
 show("body_msg",t.m_variableReqbodyErrorMsg);
 show("processor_error",t.m_variableReqbodyProcessorError);
 show("body_error",t.m_variableReqbodyError);
 std::cout << "\n";
}
int main(int argc,char**argv) {
 modsecurity::ModSecurity m;
 modsecurity::RulesSet r;
 std::cout << "VERSION " << m.whoAmI() << "\n";
 int load=r.loadFromUri(argv[1]);
 std::cout << "LOAD " << load << "\n" << r.getParserError() << "\n";
 if(load<0 || argc==2) return load<0?1:0;
 std::string body=read(argv[2]);
 modsecurity::Transaction t(&m,&r,nullptr);
 dump(t,"fresh");
 std::cout << "URI " << t.processURI("/fruit","POST","1.1") << "\n";
 std::cout << "HEADER_CT " << t.addRequestHeader("Content-Type","application/json") << "\n";
 std::cout << "HEADER_CL " << t.addRequestHeader("Content-Length",std::to_string(body.size())) << "\n";
 std::cout << "PHASE1 " << t.processRequestHeaders() << "\n"; dump(t,"phase1");
 std::cout << "APPEND " << t.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()) << "\n";
 std::cout << "PHASE2 " << t.processRequestBody() << "\n"; dump(t,"phase2");
 std::cout << "PHASE5 " << t.processLogging() << "\n"; dump(t,"phase5");
 for(const auto& x:t.m_rulesMessages) std::cout << "MESSAGE id=" << x.m_rule.m_ruleId << " phase=" << x.getPhase() << " msg=" << std::quoted(x.m_message) << " data=" << std::quoted(x.m_data) << "\n";
}

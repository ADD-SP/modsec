#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
static std::string read(const char *p) { std::ifstream f(p, std::ios::binary); return {std::istreambuf_iterator<char>(f), {}}; }
int main(int argc, char **argv) {
 if(argc != 4) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
 std::cout << "runtime=" << ms.whoAmI() << "\n";
 int rc=rules.loadFromUri(argv[1]); std::cout << "load=" << rc << "\n";
 if(rc < 0) {std::cout << rules.getParserError() << "\n"; return 1;}
 modsecurity::Transaction tx(&ms,&rules,nullptr);
 std::cout << "connection=" << tx.processConnection("127.0.0.1",10000,"127.0.0.1",80) << "\n";
 std::cout << "uri=" << tx.processURI("/fruit?apple=query","POST","1.1") << "\n";
 tx.addRequestHeader("Content-Type",argv[2]);
 std::string body=read(argv[3]);
 std::cout << "request_headers=" << tx.processRequestHeaders() << "\n";
 std::cout << "append=" << tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()) << "\n";
 std::cout << "request_body=" << tx.processRequestBody() << "\n";
 std::cout << "response_headers=" << tx.processResponseHeaders(200,"HTTP/1.1") << "\n";
 std::cout << "response_body=" << tx.processResponseBody() << "\n";
 for(const auto& m: tx.m_rulesMessages) std::cout << "marker id=" << m.m_rule.m_ruleId << " phase=" << m.getPhase()+1 << " msg=[" << m.m_message << "] data=[" << m.m_data << "]\n";
 modsecurity::ModSecurityIntervention iv{}; iv.status=200;
 bool present=tx.intervention(&iv);
 std::cout << "intervention=" << present << " status=" << iv.status << " disruptive=" << iv.disruptive << "\n";
 free(iv.url); free(iv.log);
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <vector>
#include <algorithm>
#include <cstdlib>
std::string read(const std::string &p) {std::ifstream f(p); return {std::istreambuf_iterator<char>(f),{}};}
template<class T> void collection(const char* name, T& c) {
 std::vector<const modsecurity::VariableValue*> vals; c.resolve(&vals);
 std::vector<std::string> rows;
 for(auto v:vals) {rows.push_back(v->getKeyWithCollection()+"="+v->getValue()); delete v;}
 std::sort(rows.begin(),rows.end());
 std::cout << "HOST " << name << " count=" << rows.size() << "\n";
 for(auto &r:rows) std::cout << "HOST " << r << "\n";
}
void snapshot(modsecurity::Transaction& tx, const char* stage) {
 std::cout << "STAGE " << stage << "\n";
 collection("ARGS",tx.m_variableArgs); collection("ARGS_NAMES",tx.m_variableArgsNames);
 collection("ARGS_POST",tx.m_variableArgsPost);
 auto size=tx.m_variableARGScombinedSize.resolveFirst();
 std::cout << "HOST ARGS_COMBINED_SIZE=" << (size?*size:"<absent>") << "\n";
 auto err=tx.m_variableReqbodyError.resolveFirst();
 std::cout << "HOST REQBODY_ERROR=" << (err?*err:"<absent>") << "\n";
 modsecurity::ModSecurityIntervention it{}; it.status=200;
 bool intervention=tx.intervention(&it);
 std::cout << "INTERVENTION present=" << intervention << " disruptive=" << it.disruptive << " status=" << it.status << "\n";
 free(it.url); free(it.log);
 for(const auto& m:tx.m_rulesMessages) std::cout << "MESSAGE id=" << m.m_rule.m_ruleId << " phase=" << m.getPhase() << " msg=" << m.m_message << " data=" << m.m_data << "\n";
}
int main(int argc,char**argv) {
 if(argc!=2) return 2;
 std::string stem=argv[1], body=read(stem+".body"),type=read(stem+".type");
 modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
 std::cout << "VERSION " << ms.whoAmI() << "\nFIXTURE " << stem << "\n";
 int loaded=rules.loadFromUri((stem+".conf").c_str());
 std::cout << "LOAD " << loaded << "\n";
 if(loaded<0) {std::cout<<rules.getParserError()<<"\n";return 1;}
 modsecurity::Transaction tx(&ms,&rules,nullptr);
 std::cout<<"RETURN connection="<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
 std::cout<<"RETURN uri="<<tx.processURI("/fruit?query=pear","POST","1.1")<<"\n";
 tx.addRequestHeader("Content-Type",type); tx.addRequestHeader("Content-Length",std::to_string(body.size()));
 std::cout<<"RETURN headers="<<tx.processRequestHeaders()<<"\n";
 std::cout<<"RETURN append="<<tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size())<<"\n";
 std::cout<<"RETURN body="<<tx.processRequestBody()<<"\n"; snapshot(tx,"phase2");
 std::cout<<"RETURN response_headers="<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n"; snapshot(tx,"phase3");
 std::cout<<"RETURN response_body="<<tx.processResponseBody()<<"\n";
 std::cout<<"RETURN logging="<<tx.processLogging()<<"\n"; snapshot(tx,"phase5");
}

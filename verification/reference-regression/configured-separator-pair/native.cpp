#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <cstdlib>
int main(int argc, char** argv) {
 if(argc != 2) return 1;
 std::ifstream file(argv[1], std::ios::binary); std::ostringstream buf; buf << file.rdbuf();
 if(!file || buf.str().empty()) return 2;
 modsecurity::ModSecurity engine; std::cerr << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules; int load = rules.load(buf.str().c_str());
 std::cout << "load=" << load << '\n'; if(load < 0) {std::cerr << rules.getParserError(); return 3;}
 for(const std::string location : {"body", "query"}) for(const std::string payload : {"fruit=pear:color=green", "fruit=plum:color=blue"}) {
  std::string uri = "/labels"; if(location=="query") uri += "?"+payload;
  std::string body = location=="body" ? payload : "";
  modsecurity::Transaction tx(&engine, &rules, nullptr);
  int conn=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  int setup=tx.processURI(uri.c_str(),"POST","1.1");
  tx.addRequestHeader("Host","labels.invalid");
  tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
  tx.addRequestHeader("Content-Length",std::to_string(body.size()));
  int headers=tx.processRequestHeaders();
  int append=tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
  int phase=tx.processRequestBody();
  modsecurity::ModSecurityIntervention intervention{}; bool hit=tx.intervention(&intervention);
  std::cout << "location=" << location << " payload=" << payload << " conn=" << conn << " setup=" << setup << " headers_raw=" << headers << " append_raw=" << append << " body_raw=" << phase << " intervention=" << hit << " status=" << intervention.status << " labels=";
  for(const auto &m : tx.m_rulesMessages) std::cout << '[' << m.m_message << ']';
  std::cout << '\n'; free(intervention.log); free(intervention.url);
  if(conn<0 || setup<0 || headers<0 || append<0 || phase<0) return 4;
 }
}

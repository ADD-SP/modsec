#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
int main(int argc, char **argv) {
 if (argc != 4) {std::cerr << "usage: native RULES INPUTS KEYS\n"; return 2;}
 modsecurity::ModSecurity engine;
 std::cout << "NATIVE\t" << engine.whoAmI() << "\n";
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "LOAD\t" << loaded << "\n";
 if (loaded<0) {std::cerr << rules.m_parserError.str(); return 3;}
 std::ifstream keyfile(argv[3]), inputs(argv[2]);
 if (!keyfile || !inputs) return 4;
 std::vector<std::string> keys;
 std::string line;
 while(std::getline(keyfile,line)) keys.push_back(line);
 while(std::getline(inputs,line)) {
  std::istringstream fields(line); std::string label,method,uri,body;
  std::getline(fields,label,'\t'); std::getline(fields,method,'\t');
  std::getline(fields,uri,'\t'); std::getline(fields,body,'\t');
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout<<"INPUT\t"<<label<<"\t"<<method<<"\t"<<uri<<"\t"<<body<<"\n";
  auto ret=[&](const char *name,int result){std::cout<<"RETURN\t"<<name<<"\t"<<result<<"\n";};
  auto snap=[&](const char *phase){
   std::cout<<"SNAPSHOT\t"<<phase<<"\n";
   for(const auto &m:tx.m_rulesMessages)
    std::cout<<"MESSAGE\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\t"<<m.m_reference<<"\t"<<m.m_match<<"\n";
   for(const auto &key:keys) {
    auto value=tx.m_collections.m_tx_collection->resolveFirst(key);
    std::cout<<"TX\t"<<key<<"\t"<<(value?*value:"<absent>")<<"\n";
   }
  };
  ret("connection",tx.processConnection("127.0.0.1",12000,"127.0.0.1",80));
  ret("uri",tx.processURI(uri.c_str(),method.c_str(),"1.1"));
  ret("content-type",tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded"));
  ret("request-headers",tx.processRequestHeaders()); snap("request-headers");
  ret("append-request-body",tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()));
  ret("request-body",tx.processRequestBody()); snap("request-body");
  ret("response-headers",tx.processResponseHeaders(200,"HTTP/1.1"));
  ret("response-body",tx.processResponseBody());
  ret("logging",tx.processLogging()); snap("logging");
 }
}

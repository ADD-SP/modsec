#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <string>
#include <vector>
std::string read(const std::string& p) { std::ifstream f(p,std::ios::binary); if(!f) throw std::runtime_error("cannot read "+p); std::ostringstream s;s<<f.rdbuf();return s.str(); }
void emit(const char* kind,const modsecurity::RuleMessage& m) {
 std::cout<<kind<<" id="<<m.m_rule.m_ruleId<<" origin="<<std::quoted(m.m_rule.getFileName())<<" line="<<m.m_rule.getLineNumber()<<" msg="<<std::quoted(m.m_message)<<" data="<<std::quoted(m.m_data)<<"\n";
}
void callback(void* data,const void* entry) { ++*static_cast<unsigned*>(data);emit("HOST",*static_cast<const modsecurity::RuleMessage*>(entry)); }
int main(int argc,char** argv) { try {
 if(argc<3) throw std::runtime_error("client shared|path FILE...");
 modsecurity::ModSecurity engine; engine.setServerLogCb(callback,modsecurity::RuleMessageLogProperty);
 std::cout<<"NATIVE "<<engine.whoAmI()<<"\n";
 modsecurity::RulesSet rules;
 for(int i=2;i<argc;++i) { auto bytes=read(argv[i]);std::string origin=std::string(argv[1])=="shared"?"repeated-fruit.conf":argv[i];int n=rules.load(bytes.c_str(),origin);
 std::cout<<"LOAD path="<<std::quoted(argv[i])<<" origin="<<std::quoted(origin)<<" bytes="<<bytes.size()<<" result="<<n<<" error="<<std::quoted(rules.getParserError())<<"\n";if(n<0)return 0; }
 const char* methods[]={"MANGO","LYCHEE","GUAVA","MANGO"};
 for(unsigned i=0;i<4;++i) {unsigned host=0;modsecurity::Transaction tx(&engine,&rules,&host);std::cout<<"TX "<<i<<" method="<<methods[i]<<" uri=/fruit?fruit=%20MANGO%20 version=1.1\n";
 std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
 std::cout<<"URI "<<tx.processURI("/fruit?fruit=%20MANGO%20",methods[i],"1.1")<<"\n";
 int rc=tx.processRequestHeaders();std::cout<<"HEADERS "<<rc<<" host="<<host<<" retained="<<tx.m_rulesMessages.size()<<"\n";for(const auto& m:tx.m_rulesMessages)emit("RETAINED",m); }
 }catch(const std::exception& e){std::cerr<<e.what()<<"\n";return 2;} }

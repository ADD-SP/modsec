#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <iomanip>
std::string hex(const std::string &s){std::string o;for(unsigned char c:s){o+="0123456789abcdef"[c>>4];o+="0123456789abcdef"[c&15];}return o;}
int main(int argc,char**argv){
 if(argc!=4)return 2;
 modsecurity::ModSecurity e;
 std::cerr<<"VERSION "<<e.whoAmI()<<"\n";
 e.setServerLogCb([](void*,const void*msg){const auto &m=*static_cast<const modsecurity::RuleMessage*>(msg);std::cout<<"CALL\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";}, modsecurity::RuleMessageLogProperty);
 std::ifstream f(argv[1]);std::string src((std::istreambuf_iterator<char>(f)),{});
 modsecurity::RulesSet r;int n=r.load(src.c_str());std::cout<<"LOAD\t"<<(n<0?"ERR":"OK")<<"\n";std::cerr<<"LOADED "<<n<<"\n";
 if(n<0){std::cerr<<r.getParserError()<<"\n";return 0;}
 for(int i=0;i<2;++i){
 modsecurity::Transaction t(&e,&r,nullptr);
 std::string uri=i==0?argv[2]:"/grove",body=i==0?argv[3]:"";
 t.processURI(uri.c_str(),std::string(argv[3]).empty()?"GET":"POST","1.1");
 t.addRequestHeader("Host","orchard.local");t.addRequestHeader("Content-Type","application/x-www-form-urlencoded");t.addRequestHeader("Content-Length",std::to_string(body.size()));
 for(int p=1;p<=5;++p){
 int result=0;
 if(p==1)result=t.processRequestHeaders();
 if(p==2){t.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());result=t.processRequestBody();}
 if(p==3)result=t.processResponseHeaders(200,"HTTP/1.1");
 if(p==4)result=t.processResponseBody();
 if(p==5)result=t.processLogging();
 modsecurity::ModSecurityIntervention it;modsecurity::intervention::clean(&it);bool hit=t.intervention(&it);
 std::cout<<"STAGE\t"<<i<<"\t"<<p<<"\t"<<result<<"\t"<<hit<<"\t"<<it.disruptive<<"\t"<<it.status<<"\n";
 modsecurity::intervention::free(&it);
 for(const auto&m:t.m_rulesMessages)std::cout<<"MSG\t"<<i<<"\t"<<p<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
 }
 }
}

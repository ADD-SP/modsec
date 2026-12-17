#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
int main(int argc,char**argv){
 if(argc!=3)return 2;
 std::ifstream f(argv[1],std::ios::binary),in(argv[2]);if(!f||!in)return 3;
 std::ostringstream s;s<<f.rdbuf();auto rulesText=s.str();
 modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cout<<"VERSION "<<engine.whoAmI()<<"\n";
 int loaded=rules.load(rulesText.c_str(),argv[1]);std::cout<<"LOAD "<<loaded<<" bytes="<<rulesText.size()<<" error="<<rules.getParserError()<<"\n";if(loaded<0)return 4;
 std::string line;size_t i=0;
 while(std::getline(in,line)){
 auto t=line.find('\t'),u=line.find('\t',t+1);if(t==line.npos||u==line.npos)return 5;
 auto method=line.substr(0,t),uri=line.substr(t+1,u-t-1),body=line.substr(u+1),length=std::to_string(body.size());
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"INPUT "<<i<<" "<<line<<"\n";
 std::cout<<"RETURN "<<i<<" connection "<<tx.processConnection("127.0.0.1",15321,"127.0.0.1",8080)<<"\n";
 std::cout<<"RETURN "<<i<<" uri "<<tx.processURI(uri.c_str(),method.c_str(),"1.1")<<"\n";
 tx.addRequestHeader("Host","fruit.invalid");tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");tx.addRequestHeader("Content-Length",length);
 size_t seen=0;
 for(std::string phase:{"headers","body","logging"}){
 if(phase=="body")tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size());
 int result=phase=="headers"?tx.processRequestHeaders():phase=="body"?tx.processRequestBody():tx.processLogging();
 std::cout<<"RETURN "<<i<<" "<<phase<<" "<<result<<"\n";
 size_t n=0;for(auto &m:tx.m_rulesMessages){if(n++<seen)continue;
 std::cout<<"RAW "<<i<<" "<<phase<<" "<<m.log()<<"\n";
 std::cout<<"OBS "<<i<<" "<<phase<<" "<<m.m_rule.m_ruleId<<" "<<m.m_message<<" "<<m.m_data<<"\n";}
 seen=tx.m_rulesMessages.size();
 }++i;
 }
}

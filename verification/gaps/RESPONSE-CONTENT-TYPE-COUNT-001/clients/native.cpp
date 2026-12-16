#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
int main(int argc,char**argv){
 std::string root=argv[1],line; std::ifstream mf(root+"/manifest.tsv");
 modsecurity::ModSecurity engine; std::cerr<<engine.whoAmI()<<"\n";
 while(std::getline(mf,line)) {std::istringstream in(line); std::string name,r,h; std::getline(in,name,'\t');std::getline(in,r,'\t');std::getline(in,h);
 std::ifstream rf(root+"/"+r);std::stringstream source;source<<rf.rdbuf();modsecurity::RulesSet rules;int loaded=rules.load(source.str().c_str());std::cout<<"CASE "<<name<<" LOAD "<<(loaded>=0?"ACCEPT":"REJECT")<<"\n";
 if(loaded<0){std::cout<<"ERROR "<<rules.getParserError()<<"\n";continue;}
 for(int fresh=0;fresh<3;fresh++){modsecurity::Transaction tx(&engine,&rules,nullptr);tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);tx.processURI("/fruit","GET","HTTP/1.1");
 auto dump=[&](int phase,int result){std::cout<<"TX "<<fresh<<" PHASE "<<phase<<" RESULT "<<result<<" MESSAGES";for(auto &m:tx.m_rulesMessages)std::cout<<" "<<m.m_message;std::cout<<"\n";};
 dump(1,tx.processRequestHeaders());tx.processRequestBody();if(fresh!=1){std::ifstream hf(root+"/"+h);std::string hl;while(std::getline(hf,hl)){auto t=hl.find('\t');tx.addResponseHeader(hl.substr(0,t),hl.substr(t+1));}}
 dump(3,tx.processResponseHeaders(200,"HTTP/1.1"));tx.processResponseBody();dump(5,tx.processLogging());
 }}
}

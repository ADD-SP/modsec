#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"
std::string read(const std::string &p){std::ifstream f(p,std::ios::binary);std::ostringstream s;s<<f.rdbuf();return s.str();}
std::string hex(const std::string &s){const char*h="0123456789abcdef";std::string o;for(unsigned char c:s){o+=h[c>>4];o+=h[c&15];}return o;}
int main(int argc,char**argv){
 if(argc!=2)return 2;std::string d=argv[1];std::cout<<"VERSION\t"<<modsecurity::ModSecurity().whoAmI()<<"\n";
 std::istringstream names(read(d+"/cases.txt"));std::string n;
 while(std::getline(names,n))for(std::string mode:{"text","file","include","ordered"}){
 std::string ext=mode=="include"?".root":mode=="after_good"?".goodroot":mode=="after_bad"?".badroot":".conf";
 std::string p=d+"/"+n+ext,s=read(p);modsecurity::ModSecurity engine;modsecurity::RulesSet rules;
 std::cout<<"CASE\t"<<n<<"\t"<<mode<<"\n";int rc;
 if(mode=="ordered"){rc=rules.load(read(d+"/prefix.conf").c_str(),(d+"/prefix.conf").c_str());if(rc>=0)rc=rules.load(s.c_str(),p.c_str());}
 else if(mode=="text")rc=rules.load(s.c_str());else rc=rules.loadFromUri(p.c_str());
 std::cout<<"LOAD\t"<<(rc<0?"ERR":"OK")<<"\t"<<rc<<"\n";if(rc<0){std::cout<<"ERROR\t"<<hex(rules.getParserError())<<"\n";continue;}
 int i=0;for(auto input:{std::make_pair("OPTIONS","/pomelo"),std::make_pair("GET","/pomelo"),std::make_pair("OPTIONS","/elsewhere"),std::make_pair("OPTIONS","/pomelo"),std::make_pair("GET","/guava")}){
 modsecurity::Transaction tx(&engine,&rules,nullptr);std::cout<<"TX\t"<<i++<<"\t"<<input.first<<"\t"<<input.second<<"\n";
 std::cout<<"CALL\tconnection\t"<<tx.processConnection("127.0.0.1",15292,"127.0.0.1",80)<<"\n";
 std::cout<<"CALL\turi\t"<<tx.processURI(input.second,input.first,"1.1")<<"\n";
 auto observe=[&](const char*stage,int ret){std::cout<<"CALL\t"<<stage<<"\t"<<ret<<"\n";for(auto&m:tx.m_rulesMessages){
 std::cout<<"MSG\t"<<stage<<"\t"<<m.m_rule.m_ruleId<<"\t"<<m.getPhase()<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool sep=false;for(auto&t:m.m_tags){if(sep)std::cout<<",";sep=true;std::cout<<hex(t);}std::cout<<"\t"<<hex(m.m_rule.getFileName())<<"\t"<<m.m_rule.getLineNumber()<<"\n";}};
 observe("request_headers",tx.processRequestHeaders());observe("request_body",tx.processRequestBody());observe("response_headers",tx.processResponseHeaders(200,"HTTP/1.1"));observe("response_body",tx.processResponseBody());observe("logging",tx.processLogging());
 }}}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <iomanip>
std::string hex(const std::string &s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(unsigned)c;return o.str();}
void logger(void*,const void*){}
int main(int argc,char**argv){
 if(argc!=2)return 2;
 modsecurity::ModSecurity e;e.setServerLogCb(logger);std::cerr<<e.whoAmI()<<"\n";
 std::ifstream f(argv[1]);std::string line;
 while(std::getline(f,line)){
 auto sep=line.find('|');std::string path=line.substr(0,sep),hit=line.substr(sep+1);
 modsecurity::RulesSet r;int load=r.loadFromUri(path.c_str());
 std::cout<<"LOAD\t"<<path<<"\t"<<(load<0?"ERR":"OK")<<"\n";
 if(load<0){std::cout<<"ERROR\t"<<hex(r.getParserError())<<"\n";continue;}
 int n=0;for(auto method:{hit,std::string("POST"),hit,std::string("GET")}){
 modsecurity::Transaction t(&e,&r,nullptr);
 auto snap=[&](const char* stage,int rc){
 std::cout<<"PHASE\t"<<path<<"\t"<<n<<"\t"<<stage<<"\t"<<rc<<"\n";
 std::cout<<"COUNT\t"<<path<<"\t"<<n<<"\t"<<stage<<"\t"<<t.m_rulesMessages.size()<<"\n";
 int j=0;for(const auto&m:t.m_rulesMessages){
 std::cout<<"MSG\t"<<path<<"\t"<<n<<"\t"<<stage<<"\t"<<j++<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
 int k=0;for(const auto&tag:m.m_tags)std::cout<<"TAG\t"<<path<<"\t"<<n<<"\t"<<stage<<"\t"<<j-1<<"\t"<<k++<<"\t"<<hex(tag)<<"\n";
 }};
 snap("connection",t.processConnection("127.0.0.1",1234,"127.0.0.1",80));
 int u=t.processURI("/orchard-check",method.c_str(),"1.1");std::cout<<"URI\t"<<path<<"\t"<<n<<"\t"<<method<<"\t"<<u<<"\n";
 t.addRequestHeader("Host","orchard.invalid");snap("headers",t.processRequestHeaders());
 snap("body",t.processRequestBody());t.addResponseHeader("Content-Type","text/plain");
 snap("response_headers",t.processResponseHeaders(200,"HTTP/1.1"));snap("response_body",t.processResponseBody());snap("logging",t.processLogging());++n;
 }}
}


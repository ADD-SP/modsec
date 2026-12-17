#include <fstream>
#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
std::string hex(const std::string &s) { std::string o; const char *d="0123456789abcdef"; for (unsigned char c:s){o+=d[c>>4];o+=d[c&15];}return o; }
void snapshot(modsecurity::Transaction &tx,const std::string &c,int phase,int ret){
 std::cout<<"RETURN\t"<<c<<"\t"<<phase<<"\t"<<ret<<"\n";
 int i=0;for(const auto &m:tx.m_rulesMessages){std::cout<<"MESSAGE\t"<<c<<"\t"<<phase<<"\t"<<i++<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool first=true;for(const auto &t:m.m_tags){if(!first)std::cout<<",";first=false;std::cout<<hex(t);}std::cout<<"\n";}
}
int main(int argc,char **argv){if(argc!=3)return 2;modsecurity::ModSecurity e;modsecurity::RulesSet r;int load=r.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<(load<0?"rejected":"accepted")<<"\n";if(load<0){std::cout<<"ERROR\t"<<hex(r.getParserError())<<"\n";return 0;}std::ifstream cases(argv[2]);std::string line;while(std::getline(cases,line)){auto tab=line.find('\t');auto c=line.substr(0,tab),u=line.substr(tab+1);modsecurity::Transaction tx(&e,&r,nullptr);std::cout<<"PREP\t"<<c<<"\tconnection\t"<<tx.processConnection("127.0.0.1",12000,"127.0.0.1",8080)<<"\n";std::cout<<"PREP\t"<<c<<"\turi\t"<<tx.processURI(u.c_str(),"GET","1.1")<<"\n";tx.addRequestHeader("Host","localhost");snapshot(tx,c,1,tx.processRequestHeaders());snapshot(tx,c,2,tx.processRequestBody());tx.addResponseHeader("Content-Type","text/plain");snapshot(tx,c,3,tx.processResponseHeaders(200,"HTTP/1.1"));snapshot(tx,c,4,tx.processResponseBody());snapshot(tx,c,5,tx.processLogging());} }

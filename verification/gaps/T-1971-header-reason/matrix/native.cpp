#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
#include <vector>
using namespace modsecurity;
void snap(Transaction& t,const std::string& label,int call){
 std::cout<<"snapshot="<<label<<":"<<call<<" messages="<<t.m_rulesMessages.size()<<"\n";int i=0;
 for(const auto&m:t.m_rulesMessages){
 std::cout<<"record="<<label<<":"<<call<<":"<<i++<<" associated="<<(&m.m_transaction==&t)<<" phase="<<m.getPhase()<<" id="<<m.m_rule.m_ruleId<<" path="<<std::quoted(m.m_rule.getFileName())<<" line="<<m.m_rule.getLineNumber()<<" msg="<<std::quoted(m.m_message)<<" match="<<std::quoted(m.m_match)<<" reference="<<std::quoted(m.m_reference)<<"\n";
 }
}
int main(int argc,char**argv){if(argc!=3)return 2;ModSecurity e;RulesSet r;std::cout<<"version="<<e.whoAmI()<<"\n";int loaded=r.loadFromUri(argv[1]);std::cout<<"load="<<loaded<<" error="<<r.getParserError()<<"\n";if(loaded<0)return 0;
 std::ifstream input(argv[2]);std::string line;while(std::getline(input,line)){
 std::istringstream row(line);std::vector<std::string> f;std::string s;while(std::getline(row,s,'\t'))f.push_back(s);
 Transaction t(&e,&r,nullptr);std::cout<<"case="<<f[0]<<" input="<<std::quoted(line)<<"\n";snap(t,f[0],0);
 std::cout<<"connection="<<t.processConnection("127.0.0.1",1971,"127.0.0.1",80)<<" uri="<<t.processURI("/label","GET","1.1")<<"\n";
 for(size_t i=2;i<f.size();i++){auto k=f[i].find('=');t.addRequestHeader(f[i].substr(0,k),f[i].substr(k+1));}
 std::cout<<"p1="<<t.processRequestHeaders()<<"\n";snap(t,f[0],1);
 std::cout<<"p2="<<t.processRequestBody()<<"\n";snap(t,f[0],2);
 std::cout<<"p3="<<t.processResponseHeaders(200,"HTTP/1.1")<<"\n";snap(t,f[0],3);
 std::cout<<"p4="<<t.processResponseBody()<<"\n";snap(t,f[0],4);
 for(int k=0;k<=std::stoi(f[1]);++k){std::cout<<"p5="<<t.processLogging()<<"\n";snap(t,f[0],5+k);}
 }}

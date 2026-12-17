#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
std::string hex(const std::string&s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<int(c);return o.str();}
int main(int argc,char**argv){
 if(argc!=3) { return 3; }
 modsecurity::ModSecurity engine; std::cout<<"VERSION "<<engine.whoAmI()<<"\n";modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);std::cout<<"LOAD "<<loaded<<" "<<rules.getParserError()<<"\n";if(loaded<0)return 2;
 std::ifstream in(argv[2]);std::string line;
 while(std::getline(in,line)){std::vector<std::string> c;std::istringstream s(line);std::string x;while(std::getline(s,x,'\t'))c.push_back(x);while(c.size()<4)c.push_back("");
 modsecurity::Transaction tx(&engine,&rules,nullptr);
 std::cout<<"STATUS "<<c[0]<<" uri "<<tx.processURI(c[2].c_str(),c[1].c_str(),"1.1")<<"\n";
 tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
 std::cout<<"STATUS "<<c[0]<<" p1 "<<tx.processRequestHeaders()<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<c[0]<<"\tp1\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
 tx.appendRequestBody((const unsigned char*)c[3].data(),c[3].size());
 std::cout<<"STATUS "<<c[0]<<" p2 "<<tx.processRequestBody()<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<c[0]<<"\tp2\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
 std::cout<<"STATUS "<<c[0]<<" p3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
 std::cout<<"STATUS "<<c[0]<<" p4 "<<tx.processResponseBody()<<"\n";
 std::cout<<"STATUS "<<c[0]<<" p5 "<<tx.processLogging()<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"MSG\t"<<c[0]<<"\tfinal\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
 for(const auto&m:tx.m_rulesMessages)std::cout<<"RAW\t"<<c[0]<<"\t"<<hex(m.log())<<"\n";
 }
}

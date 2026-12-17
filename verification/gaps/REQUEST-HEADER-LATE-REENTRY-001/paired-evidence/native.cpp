#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "modsecurity/transaction.h"
#include "modsecurity/rule_message.h"
#include "modsecurity/rule_with_actions.h"
static std::string read(const char *p) { std::ifstream f(p); std::ostringstream s; s<<f.rdbuf(); return s.str(); }
int main(int argc,char **argv) {
 if(argc!=4) return 2;
 modsecurity::ModSecurity ms; modsecurity::RulesSet rs;
 int loaded=rs.load(read(argv[1]).c_str(),argv[1]);
 std::cout<<"VERSION|"<<ms.whoAmI()<<"\nLOAD|"<<loaded<<"\n";
 if(loaded<0) {std::cout<<rs.getParserError(); return 1;}
 std::ifstream in(argv[2]);std::string line;
 while(std::getline(in,line)) {
 std::vector<std::string> f;std::istringstream row(line); std::string cell;
 while(std::getline(row,cell,'\t'))f.push_back(cell);
 if(f.size()!=4)return 3;
 modsecurity::Transaction tx(&ms,&rs,nullptr);
 auto snap=[&](const std::string& stage,int ret) {
 std::cout<<"STEP|"<<f[0]<<'|'<<stage<<'|'<<ret<<'\n';
 for(const auto &m:tx.m_rulesMessages) {
 std::cout<<"MSG|"<<m.m_rule.m_ruleId<<'|'<<m.m_message<<'|'<<m.m_data<<'|'<<m.m_rule.m_ver<<'|'<<m.m_rule.m_rev<<'|';
 for(const auto &tag:m.m_tags)std::cout<<tag<<',';
 std::cout<<'\n'; }
 std::cout<<"END\n";};
 snap("connection",tx.processConnection("198.51.100.81",6437,"198.51.100.82",8089));
 snap("uri",tx.processURI(f[2].c_str(),f[1].c_str(),"1.1"));
 tx.addRequestHeader("Host","orchard.invalid");tx.addRequestHeader("X-Fruit",f[3]);
 const std::string s=argv[3];
 if(s=="early")snap("early5",tx.processLogging());
 snap("headers",tx.processRequestHeaders());snap("body",tx.processRequestBody());
 tx.addResponseHeader("Content-Type","text/plain");
 snap("response_headers",tx.processResponseHeaders(202,"HTTP/1.1"));snap("response_body",tx.processResponseBody());
 snap("logging1",tx.processLogging());
 if(s=="late" || s=="twice")snap("late_headers1",tx.processRequestHeaders());
 if(s=="twice")snap("late_headers2",tx.processRequestHeaders());
 snap("logging2",tx.processLogging());
 }
}

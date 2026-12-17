#include <modsecurity/modsecurity.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <modsecurity/audit_log.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <vector>
std::string hex(const std::string &s){std::ostringstream o; for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(int)c; return o.str();}
std::vector<std::pair<std::string,std::string>> headers(const char*path){std::ifstream f(path);std::string l;std::vector<std::pair<std::string,std::string>> out;while(std::getline(f,l)){auto t=l.find('\t');out.emplace_back(l.substr(0,t),l.substr(t+1));}return out;}
int main(int argc,char**argv){auto req=headers(argv[3]);auto res=headers(argv[4]);modsecurity::ModSecurity e;std::cout<<"VERSION\t"<<e.whoAmI()<<"\n"; modsecurity::RulesSet r; int load=r.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<load<<"\t"<<hex(r.m_parserError.str())<<"\n";if(load<0)return 1; std::ifstream f(argv[2]);std::string line;while(std::getline(f,line)){std::vector<std::string> v;std::stringstream s(line);std::string x;while(std::getline(s,x,'\t'))v.push_back(x);modsecurity::Transaction t(&e,&r,v[0].c_str(),nullptr);t.processConnection("192.0.2.1",1234,"192.0.2.2",80);int a=t.processURI(v[2].c_str(),v[1].c_str(),v[3].c_str()); if(v[6]!="empty"){for(auto &h:req)t.addRequestHeader(h.first,h.second);}int b=t.processRequestHeaders();if(v[6]!="empty"){for(auto &h:res)t.addResponseHeader(h.first,h.second);}int c=t.processResponseHeaders(std::stoi(v[5]),v[4]);std::cout<<"TX\t"<<v[0]<<"\t"<<a<<","<<b<<","<<c<<"\n";for(auto &m:t.m_rulesMessages)std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\n";std::cout<<"RAW\t"<<hex(t.toOldAuditLogFormat(r.m_auditLog->getParts(),"",""))<<"\n";}}

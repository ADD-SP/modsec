#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
#include <utility>
std::vector<std::string> split(const std::string &s,char c){std::vector<std::string> r;std::istringstream f(s);std::string x;while(std::getline(f,x,c))r.push_back(x);return r;}
void dump(modsecurity::Transaction &tx,const std::string &label){std::cout<<"SNAP\t"<<label<<"\n";for(const auto &m:tx.m_rulesMessages)std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";}
int main(int argc,char **argv){if(argc!=2)return 2;std::string root=argv[1];modsecurity::ModSecurity engine;std::cerr<<engine.whoAmI()<<"\n";modsecurity::RulesSet rules;int result=rules.loadFromUri((root+"/rules.conf").c_str());if(result<0){std::cout<<"LOAD\tERROR\t"<<rules.getParserError()<<"\n";return 3;}std::cout<<"LOAD\tOK\n";std::ifstream f(root+"/inputs.tsv");std::string line;while(std::getline(f,line)){auto row=split(line,'\t');std::vector<std::pair<std::string,std::string>> hs;for(auto s:split(row.at(2),';')){auto n=s.find('=');hs.emplace_back(s.substr(0,n),s.substr(n+1));}std::cout<<"CASE\t"<<row[0]<<"\n";modsecurity::Transaction tx(&engine,&rules,nullptr);tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);tx.processURI("/fruit","GET","1.1");auto attach=[&](){for(auto &h:hs)tx.addResponseHeader(h.first,h.second);};if(row[1]=="early")attach();tx.processRequestHeaders();dump(tx,"request");tx.processRequestBody();if(row[1]=="delayed")attach();tx.processResponseHeaders(200,"HTTP/1.1");dump(tx,"response");}}

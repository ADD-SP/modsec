#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
int main(int argc,char**argv) {
 modsecurity::ModSecurity ms; std::cout << "VERSION " << ms.whoAmI() << "\n";
 modsecurity::RulesSet rules; int load=rules.loadFromUri(argv[1]); std::cout<<"LOAD "<<load<<"\n"; if(load<0){std::cout<<rules.m_parserError.str();return 1;}
 std::ifstream input(argv[2]); std::string line;
 while(std::getline(input,line)) {std::stringstream s(line);std::string v;std::vector<std::string> f;while(std::getline(s,v,'\t'))f.push_back(v);
 modsecurity::Transaction tx(&ms,&rules,f[0].c_str(),nullptr);
 std::cout<<"TX "<<f[0]<<" connection="<<tx.processConnection("192.0.2.1",1234,"192.0.2.2",80)<<" uri="<<tx.processURI(f[2].c_str(),f[1].c_str(),f[3].c_str());
 if(f[6]=="ordered") {tx.addRequestHeader("X-Fruit","apple");tx.addRequestHeader("X-Fruit","pear");tx.addRequestHeader("X-Fruit-Order","plum");tx.addResponseHeader("X-Fruit","peach");tx.addResponseHeader("X-Fruit","apricot");tx.addResponseHeader("X-Fruit-Order","cherry");}
 if(f[6]=="changed") {tx.addRequestHeader("X-Fruit","mango");tx.addResponseHeader("X-Fruit","melon");}
 std::cout<<" request="<<tx.processRequestHeaders()<<" response="<<tx.processResponseHeaders(std::stoi(f[4]),f[5])<<" logging="<<tx.processLogging()<<"\n";
 for(auto &m:tx.m_rulesMessages) std::cout<<"MESSAGE "<<m.m_message<<"\n";
 }
}

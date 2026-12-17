#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>
std::string hex(const std::string&s){const char*h="0123456789abcdef";std::string o;for(unsigned char c:s){o+=h[c>>4];o+=h[c&15];}return o;}
int main(int argc,char**argv){
if(argc!=2)return 2;std::string root=argv[1],line;
modsecurity::ModSecurity engine;std::cerr<<engine.whoAmI()<<"\n";
std::ifstream cases(root+"/cases.txt");
while(std::getline(cases,line)){auto tab=line.find('\t');auto c=line.substr(0,tab),h=line.substr(tab+1);modsecurity::RulesSet rules;
if(rules.loadFromUri((root+"/"+c+".conf").c_str())<0){std::cerr<<rules.m_parserError.str();return 3;}
std::cout<<"LOAD\t"<<c<<"\t"<<h<<"\tOK\n";
std::vector<std::pair<std::string,std::string>> headers;std::ifstream input(root+"/"+h+".tsv");while(std::getline(input,line)){auto t=line.find('\t');headers.emplace_back(line.substr(0,t),line.substr(t+1));}
for(int repeat=0;repeat<3;repeat++){modsecurity::Transaction tx(&engine,&rules,nullptr);tx.processURI("/orchard/nectarine","PATCH","1.1");tx.addRequestHeader("Host","orchard.invalid");for(auto&nv:headers)tx.addResponseHeader(nv.first,nv.second);
for(int phase=1;phase<=3;phase++){int r=phase==1?tx.processRequestHeaders():phase==2?tx.processRequestBody():tx.processResponseHeaders(200,"HTTP/1.1");
std::string prefix=c+"\t"+h+"\t"+std::to_string(repeat)+"\t"+std::to_string(phase);
std::cout<<"RETURN\t"<<prefix<<"\t"<<r<<"\n";int i=0;for(auto&m:tx.m_rulesMessages){std::cout<<"MSG\t"<<prefix<<"\t"<<i++<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool first=true;for(auto&t:m.m_tags){if(!first)std::cout<<",";first=false;std::cout<<hex(t);}std::cout<<"\n";}
for(auto key:{"p1s3","p1s3n","p1s9","p1s9n"}){auto v=tx.m_collections.m_tx_collection->resolveFirst(key);std::cout<<"TX\t"<<prefix<<"\t"<<key<<"\t"<<(v?hex(*v):"-")<<"\n";}
}
}
}
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
int main(){for(auto name:{"STATUS","STATUS_LINE"}){modsecurity::RulesSet r;std::string path=std::string("/tmp/t1673/evidence/")+name+".conf";std::cout<<name<<" "<<r.loadFromUri(path.c_str())<<" "<<r.getParserError()<<"\n";}}

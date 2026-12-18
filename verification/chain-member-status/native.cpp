#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <fstream>
#include <sstream>
int main(int argc, char **argv) { if(argc!=2)return 2; std::ifstream in(argv[1]);std::stringstream s;s<<in.rdbuf();modsecurity::ModSecurity m;modsecurity::RulesSet r;int n=r.load(s.str().c_str());std::cout<<"load="<<n<<" error="<<r.getParserError()<<"\n";if(n<0)return 0;modsecurity::Transaction t(&m,&r,nullptr);t.processConnection("127.0.0.1",123,"127.0.0.1",80);t.processURI("/match-this","GET","1.1");t.addRequestHeader("Host","localhost");t.processRequestHeaders();t.processRequestBody();modsecurity::ModSecurityIntervention i{};i.status=200;t.intervention(&i);std::cout<<"status="<<i.status<<" disruptive="<<i.disruptive<<"\n";}

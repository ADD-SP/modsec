#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
using namespace modsecurity;
int main(int argc,char**argv){ModSecurity e; RulesSet r; int n=r.loadFromUri(argv[1]); std::cout<<"load="<<n<<" error="<<r.getParserError()<<"\n"; if(n<0)return 2; for(int j=0;j<2;++j){Transaction t(&e,&r,nullptr);t.processConnection("127.0.0.1",1234,"127.0.0.1",80);t.processURI("/","GET","1.1");t.addRequestHeader("Host","localhost");t.processRequestHeaders();ModSecurityIntervention it{};bool blocked=t.intervention(&it);std::cout<<"tx="<<j<<" intervention="<<blocked<<" status="<<it.status<<"\n";}}

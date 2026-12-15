#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
using namespace modsecurity;
int main(int argc,char**argv){ModSecurity e; RulesSet r; int n=r.loadFromUri(argv[1]); std::cout<<"load="<<n<<" error="<<r.getParserError()<<"\n"; if(n<0)return 2; for(int ready=0;ready<2;++ready){Transaction t(&e,&r,nullptr);t.processConnection("127.0.0.1",1234,"127.0.0.1",80);t.processURI("/","POST","1.1");t.addRequestHeader("Host","localhost");if(ready)t.addRequestHeader("Ready","yes");t.processRequestHeaders();ModSecurityIntervention it{};bool blocked=t.intervention(&it);std::cout<<"ready="<<ready<<" intervention="<<blocked<<" status="<<it.status<<"\n";}}

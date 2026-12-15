#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
int main(int argc,char**argv) {
 if(argc!=4)return 2;
 modsecurity::ModSecurity engine; modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]); std::cout<<"load="<<loaded<<"\n";
 if(loaded<0){std::cout<<"parser_error="<<rules.getParserError()<<"\n";return 1;}
 const std::string mode=argv[2], body=argv[3];
 modsecurity::Transaction tx(&engine,&rules,"req-body-length-phase-control",nullptr);
 int conn=tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
 int uri=tx.processURI("/", "POST", "1.1");
 std::cout<<"connection="<<conn<<" uri="<<uri<<"\n";
 tx.addRequestHeader("Host","localhost");
 tx.addRequestHeader("Content-Type","text/plain");
 std::cout<<"phase1="<<tx.processRequestHeaders()<<"\n";
 if(mode=="present"){ int n=tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()); std::cout<<"append="<<n<<"\n"; }
 modsecurity::ModSecurityIntervention init{}; bool before=tx.intervention(&init);
 std::cout<<"before_phase2_intervention="<<before<<" status="<<init.status<<"\n";
 int phase2=tx.processRequestBody(); std::cout<<"phase2="<<phase2<<"\n";
 modsecurity::ModSecurityIntervention out{}; bool hit=tx.intervention(&out);
 std::cout<<"after_phase2_intervention="<<hit<<" status="<<out.status<<" body_length_getter="<<tx.getRequestBodyLength()<<"\n";
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int main(int argc,char**argv){
 std::string cfg=argv[1], mode=argv[2], ct=argv[3]; int n=std::stoi(argv[4]);
 ModSecurity ms; RulesSet rules; int l=rules.load(cfg.c_str());
 std::cout<<"load="<<l<<" err="<<"\n";
 if(l<0)return 0;
 Transaction tx(&ms,&rules,"synthetic",nullptr);
 tx.processConnection("127.0.0.1",1234,"127.0.0.1",80); tx.processURI("/","POST","1.1");
 tx.addRequestHeader("Host","localhost"); tx.addRequestHeader("Content-Length",std::to_string(n)); if(ct!="default")tx.addRequestHeader("Content-Type",ct);
 int h=tx.processRequestHeaders(); std::string b=(ct=="application/x-www-form-urlencoded" && n>=2 ? "a="+std::string(n-2,'x') : std::string(n,'x')); int a=tx.appendRequestBody((const unsigned char*)b.data(),b.size()); int p=tx.processRequestBody();
 ModSecurityIntervention it{}; bool blocked=tx.intervention(&it);
 std::cout<<"headers="<<h<<" append="<<a<<" body="<<p<<" intervention="<<blocked<<" status="<<it.status<<" bodylen="<<tx.getRequestBodyLength()<<"\n";
}

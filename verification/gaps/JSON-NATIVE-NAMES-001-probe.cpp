#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
using namespace modsecurity;
int main(){
 ModSecurity ms;
 const char* targets[]={"ARGS_NAMES","ARGS_NAMES:grove.plum","ARGS_NAMES:plum","ARGS:grove.plum","ARGS:plum"};
 for(int i=0;i<5;i++){
  std::string rule="SecRuleEngine On\nSecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:99,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\nSecRule "+std::string(targets[i])+" \"@contains "+(i<3?"plum":"ripe")+"\" \"id:1,phase:2,deny,status:403\"\n";
  RulesSet rules; int loaded=rules.load(rule.c_str());
  Transaction tx(&ms,&rules,nullptr); std::string uri="/", method="POST", proto="HTTP/1.1", ct="application/json";
  tx.processConnection("127.0.0.1",12345,"127.0.0.1",80); tx.processURI(uri.c_str(),proto.c_str(),method.c_str());
  tx.addRequestHeader("Content-Type",ct); tx.processRequestHeaders(); std::string body="{\"grove\":{\"plum\":\"ripe\"}}"; tx.appendRequestBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()); int br=tx.processRequestBody(); ModSecurityIntervention in{}; int hit=tx.intervention(&in);
  std::cout<<targets[i]<<" load="<<loaded<<" body="<<br<<" hit="<<hit<<" status="<<in.status<<"\n";
 }
}

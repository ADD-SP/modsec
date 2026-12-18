#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int main(){ModSecurity ms; RulesSet rules; const char *rs="SecRuleEngine On\nSecRule FILES:upload \"@rx .*\" \"id:999,phase:2,deny,status:403\"\n"; std::string e; if(rules.load(rs,e)<0){std::cerr<<e;return 2;} std::string vals[]={"filename=\"leaf.txt\"","filename= \"leaf.txt\"","filename=\t\"leaf.txt\"","filename=leaf.txt","filename=\"","filename*=utf-8''star.txt; filename=\"ordinary.txt\""}; for(auto &v: vals){Transaction t(&ms,&rules,nullptr); t.processURI("/","HTTP/1.1","1.1"); t.addRequestHeader("Content-Type","multipart/form-data; boundary=b"); t.processRequestHeaders(); std::string body="--b\r\nContent-Disposition: form-data; name=\"upload\"; "+v+"\r\n\r\npayload\r\n--b--\r\n"; t.appendRequestBody((const unsigned char*)body.data(),body.size()); int rc=t.processRequestBody(); ModSecurityIntervention i; bool intr=t.intervention(&i); std::cout<<v<<" => rc="<<rc<<" intervention="<<intr<<" status="<<i.status<<" url="<<(i.url?i.url:"-")<<"\n"; }}

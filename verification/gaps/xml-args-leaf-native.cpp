#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <string>
using namespace modsecurity;
int main(){ModSecurity ms; RulesSet rules; int n=rules.loadFromUri("/tmp/rules.conf"); std::cout<<"load="<<n<<"\n"; for(auto p:{"REQUEST_METHOD","ARGS:xml.fruit","ARGS:fruit","ARGS_NAMES:fruit","ARGS_NAMES:xml.fruit","ARGS"}) { std::ofstream f("/tmp/one.conf"); f<<"SecRuleEngine On\nSecRequestBodyAccess On\nSecParseXmlIntoArgs On\nSecAction \"id:931000,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule "<<p<<" \"@streq "<<(std::string(p)=="REQUEST_METHOD"?"POST":"apple")<<"\" \"id:931001,phase:2,deny,status:403\"\n"; f.close(); RulesSet rs; int loaded=rs.loadFromUri("/tmp/one.conf"); Transaction tx(&ms,&rs,"x",nullptr); int u=tx.processURI("/fruit","POST","HTTP/1.1"); int h=tx.addRequestHeader("Content-Type","application/xml"); int ph=tx.processRequestHeaders(); std::string b="<root><fruit>apple</fruit><fruit>pear</fruit></root>"; int a=tx.appendRequestBody((const unsigned char*)b.data(),b.size()); int body=tx.processRequestBody(); ModSecurityIntervention it{}; bool ir=tx.intervention(&it); std::cout<<p<<" load="<<loaded<<" uri="<<u<<" header="<<h<<" phase1="<<ph<<" append="<<a<<" phase2="<<body<<" intervention="<<ir<<" status="<<it.status<<"\n"; }}

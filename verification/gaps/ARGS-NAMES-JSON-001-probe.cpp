#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
using namespace modsecurity;
void run(const std::string& label,const std::string& target,const std::string& body,bool json,const std::string& expected) {
 ModSecurity ms; std::string rulesText="SecRuleEngine On\n";
 if(json) rulesText += "SecRequestBodyAccess On\nSecRule REQUEST_HEADERS:Content-Type \"@contains application/json\" \"id:900,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n";
 rulesText += "SecRule "+target+" \"@streq "+expected+"\" \"id:901,phase:"+(json?"2":"1")+",deny,status:403\"\n";
 RulesSet rs; int n=rs.load(rulesText.c_str()); Transaction tx(&ms,&rs,nullptr); std::string uri=json?"/":"/?fruit=pear", method=json?"POST":"GET", proto="HTTP/1.1", ct="application/json";
 tx.processConnection("127.0.0.1",12345,"127.0.0.1",80); tx.processURI(uri.c_str(),method.c_str(),proto.c_str()); if(json)tx.addRequestHeader("Content-Type",ct); tx.processRequestHeaders(); int br=0; if(json){tx.appendRequestBody((const unsigned char*)body.data(),body.size());br=tx.processRequestBody();} ModSecurityIntervention in{}; int hit=tx.intervention(&in); std::cout<<label<<" load="<<n<<" body="<<br<<" hit="<<hit<<" status="<<in.status<<"\n";
}
int main(){run("query-name","ARGS_NAMES:fruit","",false,"fruit");run("query-value","ARGS:fruit","",false,"pear");run("json-top-name-aggregate-unprefixed","ARGS_NAMES",R"({"fruit":"ripe"})",true,"fruit");run("json-top-name-aggregate-prefixed","ARGS_NAMES",R"({"fruit":"ripe"})",true,"json.fruit");run("json-top-name","ARGS_NAMES:fruit",R"({"fruit":"ripe"})",true,"json.fruit");run("json-nested-value-aggregate","ARGS",R"({"grove":{"plum":"ripe"}})",true,"ripe");run("json-nested-name-aggregate-unprefixed","ARGS_NAMES",R"({"grove":{"plum":"ripe"}})",true,"grove.plum");run("json-nested-name-aggregate-prefixed","ARGS_NAMES",R"({"grove":{"plum":"ripe"}})",true,"json.grove.plum");run("json-nested-name-unprefixed-selector","ARGS_NAMES:grove.plum",R"({"grove":{"plum":"ripe"}})",true,"json.grove.plum");run("json-nested-name-lowercase-selector","ARGS_NAMES:json.grove.plum",R"({"grove":{"plum":"ripe"}})",true,"json.grove.plum");run("json-nested-name-uppercase-selector","ARGS_NAMES:JSON.grove.plum",R"({"grove":{"plum":"ripe"}})",true,"json.grove.plum");run("json-nested-value","ARGS:grove.plum",R"({"grove":{"plum":"ripe"}})",true,"ripe");}

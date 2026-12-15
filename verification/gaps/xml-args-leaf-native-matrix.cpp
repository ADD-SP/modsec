#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <string>
using namespace modsecurity;
int main(){ ModSecurity ms; const char* bodies[]={"<root><fruit>apple</fruit></root>","<fruit>apple</fruit>","<root><fruit>apple</fruit><fruit>pear</fruit></root>","<root><fruit color=\"green\">apple</fruit></root>"}; const char* labels[]={"nested-single","root-single","nested-repeated","nested-attribute"}; const char* vars[]={"REQUEST_METHOD","ARGS","ARGS:xml.root.fruit","ARGS:xml.fruit","ARGS:fruit","ARGS_NAMES:xml.root.fruit","ARGS_NAMES:xml.fruit","ARGS_NAMES:fruit"}; for(int bi=0;bi<4;bi++) for(auto var:vars){std::ofstream f("/tmp/xmlmatrix.conf"); f<<"SecRuleEngine On\nSecRequestBodyAccess On\nSecParseXmlIntoArgs On\nSecAction \"id:931000,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule "<<var<<" \"@streq "<<(std::string(var)=="REQUEST_METHOD"?"POST":(std::string(var).find("NAMES")!=std::string::npos?"xml.fruit":"apple"))<<"\" \"id:931001,phase:2,deny,status:403\"\n"; f.close(); RulesSet rs; auto n=rs.loadFromUri("/tmp/xmlmatrix.conf"); Transaction tx(&ms,&rs,"x",nullptr); tx.processURI("/fruit","POST","HTTP/1.1"); tx.addRequestHeader("Content-Type","application/xml"); tx.processRequestHeaders(); std::string b=bodies[bi]; tx.appendRequestBody((const unsigned char*)b.data(),b.size()); tx.processRequestBody(); ModSecurityIntervention it{}; bool hit=tx.intervention(&it); std::cout<<labels[bi]<<" "<<var<<" loaded="<<n<<" hit="<<hit<<" status="<<it.status<<"\n"; }}

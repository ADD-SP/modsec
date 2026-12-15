#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <cstring>
#include <iostream>
#include <string>
using namespace modsecurity;
static void cb(void*, const void* p){std::cout << (const char*)p << "\n";}
int main(){ModSecurity ms; ms.setServerLogCb(cb, TextLogProperty); RulesSet rs; const char* cfg="SecRuleEngine On\nSecRequestBodyAccess On\nSecParseXmlIntoArgs On\nSecAction \"id:931000,phase:1,pass,ctl:requestBodyProcessor=XML\"\nSecRule ARGS \"@streq apple\" \"id:931001,phase:2,pass,log,msg:'matched=%{MATCHED_VAR_NAME}'\"\n"; std::cout<<"load="<<rs.load(cfg)<<"\n"; Transaction tx(&ms,&rs,"x",nullptr); tx.processURI("/fruit","POST","HTTP/1.1"); tx.addRequestHeader("Content-Type","application/xml"); tx.processRequestHeaders(); std::string b="<root><fruit>apple</fruit></root>"; tx.appendRequestBody((const unsigned char*)b.data(),b.size()); tx.processRequestBody(); tx.processLogging();}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <memory>
#include <string>
static void cb(void *, const void *msg) { std::cout << "LOG " << static_cast<const char*>(msg) << "\n"; }
int main(int argc,char**argv) {
  std::string proto=argc>1?argv[1]:"HTTP/1.1";
  modsecurity::ModSecurity ms; ms.setServerLogCb(cb);
  modsecurity::RulesSet rules;
  std::string text="SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\n"
    "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69130,phase:1,pass,log,msg:'P1_MATCH'\"\n"
    "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69131,phase:3,pass,log,msg:'P3_MATCH',setvar:TX.capture=%{RESPONSE_PROTOCOL}\"\n"
    "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69134,phase:4,pass,log,msg:'P4_MATCH'\"\n"
    "SecRule RESPONSE_BODY \"@streq label\" \"id:69137,phase:4,pass,log,msg:'P4_BODY_CONTROL'\"\n"
    "SecRule RESPONSE_PROTOCOL \"@streq HTTP/1.1\" \"id:69135,phase:5,pass,log,msg:'P5_MATCH'\"\n"
    "SecRule TX:capture \"@streq HTTP/1.1\" \"id:69136,phase:5,pass,log,msg:'MACRO_CAPTURE_MATCH'\"\n";
  int loaded=rules.load(text.c_str()); std::cout<<"VERSION "<<ms.whoAmI()<<" LOAD "<<loaded<<"\n";
  if(loaded<0){std::cout<<rules.getParserError()<<"\n";return 2;}
  modsecurity::Transaction tx(&ms,&rules,nullptr);
  tx.processConnection("127.0.0.1",1234,"127.0.0.1",80);
  tx.processURI("/label","GET","1.1"); tx.processRequestHeaders(); tx.processRequestBody();
  tx.addResponseHeader("Content-Type", "text/plain"); std::cout<<"PH3 "<<tx.processResponseHeaders(200,proto)<<"\n"; const unsigned char body[] = "label"; tx.appendResponseBody(body,5); std::cout<<"PH4 "<<tx.processResponseBody()<<"\n"; std::cout<<"PH5 "<<tx.processLogging()<<"\n";
}

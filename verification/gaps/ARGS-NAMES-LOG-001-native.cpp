#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
using namespace modsecurity;
static void cb(void*, const void* p){std::cout << (const char*)p << "\n";}
int main(){ModSecurity ms;ms.setServerLogCb(cb,TextLogProperty);RulesSet rs;const char* cfg="SecRuleEngine On\nSecRule &ARGS_NAMES \"@eq 1\" \"id:98103,phase:2,pass,log,msg:'p2'\"\nSecRule &ARGS_NAMES \"@eq 1\" \"id:98104,phase:5,pass,log,msg:'p5'\"\nSecRule &ARGS_NAMES \"@eq 2\" \"id:98105,phase:5,pass,log,msg:'p5two'\"\nSecRule &ARGS \"@eq 1\" \"id:98106,phase:5,pass,log,msg:'args'\"\n";std::cout<<"LOAD "<<rs.load(cfg)<<"\n"; Transaction tx(&ms,&rs,"x",nullptr);tx.processURI("/fruit?fruit=apple","GET","HTTP/1.1");std::cout<<"P1 "<<tx.processRequestHeaders()<<"\nP2 "<<tx.processRequestBody()<<"\nP3 "<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\nP4 "<<tx.processResponseBody()<<"\nP5 "<<tx.processLogging()<<"\n";}

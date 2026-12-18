#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/debug_log.h>
#include <iostream>
#include <sstream>
#include <string>
struct Sink: modsecurity::debug_log::DebugLog { std::string out; int getDebugLogLevel() override { return 9; } void write(int l,const std::string&m) override { out += "["+std::to_string(l)+"] "+m+"\n"; } void write(int l,const std::string&id,const std::string&uri,const std::string&m) override { write(l,"["+id+"] ["+uri+"] "+m); } };
int main(){auto *sink=new Sink;modsecurity::ModSecurity ms;modsecurity::RulesSet rs(sink);ms.setConnectorInformation("bounded synthetic diagnostic check");std::string rules="SecRuleEngine On\nSecDebugLogLevel 9\nSecAction \"id:732010,phase:1,pass,log,setvar:TX.fruit=pear\"\nSecRule TX:fruit \"@streq pear\" \"id:732011,phase:1,pass,nolog\"\nSecRule TX:fruit \"@streq pear\" \"id:732012,phase:2,pass,nolog\"\n";if(rs.load(rules.c_str())<0){std::cerr<<rs.getParserError();return 2;}std::stringstream server;modsecurity::Transaction tx(&ms,&rs,&server);tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);tx.processURI("/fruit/pear","GET","HTTP/1.1");tx.addRequestHeader("Host","example.test");tx.processRequestHeaders();tx.processRequestBody();std::cout<<sink->out;}

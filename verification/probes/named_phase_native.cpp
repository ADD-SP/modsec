// Public-API v3.0.17 probe for named/numeric phase scheduling.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <string>
using namespace modsecurity;
static void run(const std::string &phase) {
  ModSecurity engine; RulesSet rules;
  std::string cfg="SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecRule REQUEST_METHOD \"@streq GET\" \"id:40901,phase:"+phase+",pass,log,msg:'fruit apple'\"\n";
  int loaded=rules.load(cfg.c_str());
  std::cout<<"phase="<<phase<<" load="<<loaded;
  if(loaded<0){std::cout<<" error="<<rules.m_parserError.str()<<"\n"; return;}
  Transaction tx(&engine,&rules,nullptr);
  auto count=[&](){std::cout<<" messages="<<tx.m_rulesMessages.size();};
  int rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  if(rc>=0)rc=tx.processURI("/fruit","GET","HTTP/1.1");
  if(rc>=0)rc=tx.processRequestHeaders(); std::cout<<" request="<<rc; count();
  if(rc>=0)rc=tx.processRequestBody(); std::cout<<" request_body="<<rc; count();
  if(rc>=0)rc=tx.addResponseHeader("Content-Type","text/plain");
  if(rc>=0)rc=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<" response_headers="<<rc; count();
  const std::string body="ordinary fruit apple response body";
  if(rc>=0)rc=tx.appendResponseBody((const unsigned char*)body.data(),body.size());
  if(rc>=0)rc=tx.processResponseBody(); std::cout<<" response_body="<<rc; count();
  if(rc>=0)rc=tx.processLogging(); std::cout<<" logging="<<rc; count();
  if(!tx.m_rulesMessages.empty()) std::cout<<" message="<<RuleMessage::log(tx.m_rulesMessages.back());
  std::cout<<"\n";
}
static void runDefault(const std::string &phase) {
  ModSecurity engine; RulesSet rules;
  std::string cfg="SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecDefaultAction \"phase:"+phase+",pass,log,msg:'fruit default'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:40902\"\n";
  int loaded=rules.load(cfg.c_str());
  std::cout<<"default_phase="<<phase<<" load="<<loaded;
  if(loaded<0){std::cout<<" error="<<rules.m_parserError.str()<<"\n"; return;}
  Transaction tx(&engine,&rules,nullptr);
  auto count=[&](){std::cout<<" messages="<<tx.m_rulesMessages.size();};
  int rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  if(rc>=0)rc=tx.processURI("/fruit","GET","HTTP/1.1");
  if(rc>=0)rc=tx.processRequestHeaders(); std::cout<<" request="<<rc; count();
  if(rc>=0)rc=tx.processRequestBody(); std::cout<<" request_body="<<rc; count();
  if(rc>=0)rc=tx.addResponseHeader("Content-Type","text/plain");
  if(rc>=0)rc=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<" response_headers="<<rc; count();
  const std::string body="ordinary fruit apple response body";
  if(rc>=0)rc=tx.appendResponseBody((const unsigned char*)body.data(),body.size());
  if(rc>=0)rc=tx.processResponseBody(); std::cout<<" response_body="<<rc; count();
  if(rc>=0)rc=tx.processLogging(); std::cout<<" logging="<<rc; count();
  if(!tx.m_rulesMessages.empty()) std::cout<<" message="<<RuleMessage::log(tx.m_rulesMessages.back());
  std::cout<<"\n";
}
static void runAction(const std::string &phase) {
  ModSecurity engine; RulesSet rules;
  std::string cfg="SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecAction \"id:40903,phase:"+phase+",pass,log,msg:'fruit action'\"\n";
  int loaded=rules.load(cfg.c_str());
  std::cout<<"action_phase="<<phase<<" load="<<loaded;
  if(loaded<0){std::cout<<" error="<<rules.m_parserError.str()<<"\n"; return;}
  Transaction tx(&engine,&rules,nullptr);
  auto count=[&](){std::cout<<" messages="<<tx.m_rulesMessages.size();};
  int rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  if(rc>=0)rc=tx.processURI("/fruit","GET","HTTP/1.1");
  if(rc>=0)rc=tx.processRequestHeaders(); std::cout<<" request="<<rc; count();
  if(rc>=0)rc=tx.processRequestBody(); std::cout<<" request_body="<<rc; count();
  if(rc>=0)rc=tx.addResponseHeader("Content-Type","text/plain");
  if(rc>=0)rc=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<" response_headers="<<rc; count();
  const std::string body="ordinary fruit apple response body";
  if(rc>=0)rc=tx.appendResponseBody((const unsigned char*)body.data(),body.size());
  if(rc>=0)rc=tx.processResponseBody(); std::cout<<" response_body="<<rc; count();
  if(rc>=0)rc=tx.processLogging(); std::cout<<" logging="<<rc; count();
  if(!tx.m_rulesMessages.empty()) std::cout<<" message="<<RuleMessage::log(tx.m_rulesMessages.back());
  std::cout<<"\n";
}
static void runDefaultExplicit(const std::string &defaultPhase, const std::string &rulePhase) {
  ModSecurity engine; RulesSet rules;
  std::string cfg="SecRuleEngine On\nSecResponseBodyAccess On\nSecResponseBodyMimeType text/plain\nSecDefaultAction \"phase:"+defaultPhase+",pass,log,msg:'fruit default'\"\nSecRule REQUEST_METHOD \"@streq GET\" \"id:40904,phase:"+rulePhase+"\"\n";
  int loaded=rules.load(cfg.c_str()); std::cout<<"default_explicit="<<defaultPhase<<" rule_phase="<<rulePhase<<" load="<<loaded;
  if(loaded<0){std::cout<<" error="<<rules.m_parserError.str()<<"\n"; return;}
  Transaction tx(&engine,&rules,nullptr);
  int rc=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  if(rc>=0)rc=tx.processURI("/fruit","GET","HTTP/1.1");
  if(rc>=0)rc=tx.processRequestHeaders(); std::cout<<" request="<<rc<<" messages="<<tx.m_rulesMessages.size();
  if(rc>=0)rc=tx.processRequestBody(); std::cout<<" request_body="<<rc<<" messages="<<tx.m_rulesMessages.size();
  if(rc>=0)rc=tx.addResponseHeader("Content-Type","text/plain");
  if(rc>=0)rc=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<" response_headers="<<rc<<" messages="<<tx.m_rulesMessages.size();
  const std::string body="ordinary fruit apple response body";
  if(rc>=0)rc=tx.appendResponseBody((const unsigned char*)body.data(),body.size());
  if(rc>=0)rc=tx.processResponseBody(); std::cout<<" response_body="<<rc<<" messages="<<tx.m_rulesMessages.size();
  if(rc>=0)rc=tx.processLogging(); std::cout<<" logging="<<rc<<" messages="<<tx.m_rulesMessages.size();
  if(!tx.m_rulesMessages.empty()) std::cout<<" message="<<RuleMessage::log(tx.m_rulesMessages.back());
  std::cout<<"\n";
}
int main(){std::cout<<ModSecurity().whoAmI()<<"\n"; for(auto p:{"REQUEST","request","LOGGING","logging","1","2","3","4","5","0","6","bogus","REQUEST_BODY","RESPONSE","RESPONSE_BODY"})run(p); for(auto p:{"REQUEST","request","RESPONSE","response","LOGGING","logging","1","2","3","4","5","0","6","bogus","REQUEST_BODY","RESPONSE_BODY"})runDefault(p); for(auto p:{"REQUEST","request","RESPONSE","response","LOGGING","logging","1","2","3","4","5","0","6","bogus","REQUEST_BODY","RESPONSE_BODY"})runAction(p); for(auto p:{"REQUEST","RESPONSE","LOGGING","1","2","4","5"})runDefaultExplicit(p,p);}

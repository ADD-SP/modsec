#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include <cstdlib>

static std::string read(const char *p) { std::ifstream f(p, std::ios::binary); return {std::istreambuf_iterator<char>(f), {}}; }
int main() {
  modsecurity::ModSecurity ms; std::string rules=read("fixtures/rules.conf");
  modsecurity::RulesSet rs; int loaded=rs.load(rules.c_str());
  std::cout << "VERSION " << ms.whoAmI() << "\nLOAD " << loaded << " ERROR " << rs.getParserError() << "\n";
  if (loaded < 0) return 2;
  struct C { const char *name,*uri,*body; } cases[]={
    {"object-and-query","/fruit?apple=query","fixtures/object.body"},
    {"query-positive","/fruit?apple=query","fixtures/query.body"},
    {"object-no-label","/fruit?pear=gold","fixtures/object-no-label.body"},
    {"array-labels","/fruit","fixtures/array.body"},
    {"array-one-positive","/fruit","fixtures/array-one.body"},
    {"array-no-label","/fruit?pear=gold","fixtures/array-no-label.body"}};
  for (auto c: cases) {
    std::string body=read(c.body); modsecurity::Transaction tx(&ms,&rs,nullptr);
    std::cout << "CASE "<<c.name<<" INPUT uri="<<c.uri<<" body="<<body<<"\n";
    std::cout<<"CONNECTION "<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080)<<"\n";
    std::cout<<"URI "<<tx.processURI(c.uri,"POST","1.1")<<"\n";
    std::cout<<"HEADER host "<<tx.addRequestHeader("Host","local.fixture")<<"\n";
    std::cout<<"HEADER type "<<tx.addRequestHeader("Content-Type","application/json")<<"\n";
    std::cout<<"HEADER length "<<tx.addRequestHeader("Content-Length",std::to_string(body.size()))<<"\n";
    std::cout<<"HEADERS "<<tx.processRequestHeaders()<<"\n";
    std::cout<<"APPEND "<<tx.appendRequestBody((const unsigned char*)body.data(),body.size())<<"\nBODY "<<tx.processRequestBody()<<"\n";
    modsecurity::ModSecurityIntervention iv={};iv.status=200; int intervention=tx.intervention(&iv);
    std::cout<<"INTERVENTION "<<intervention<<" status="<<iv.status<<" disruptive="<<iv.disruptive<<"\n";
    if (iv.url) free(iv.url);
    if (iv.log) free(iv.log);
    for(const auto&m:tx.m_rulesMessages)std::cout<<"MESSAGE id="<<m.m_rule.m_ruleId<<" phase="<<m.getPhase()<<" msg="<<m.m_message<<" data="<<m.m_data<<" match="<<m.m_match<<"\n";
  }
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <vector>
using namespace modsecurity;
std::string q(const std::string &s) {
 std::ostringstream o; o << '"';
 for (unsigned char c:s) { if(c=='"'||c=='\\') o << '\\' << c; else if(c<32) o<<"\\u"<<std::hex<<std::setw(4)<<std::setfill('0')<<int(c)<<std::dec; else o<<c; }
 o << '"'; return o.str();
}
void message(const char* channel, const RuleMessage &r) {
 std::cout<<"{\"kind\":"<<q(channel)<<",\"id\":"<<r.m_rule.m_ruleId<<",\"message\":"<<q(r.m_message)<<",\"data\":"<<q(r.m_data)<<"}\n";
}
void cb(void*, const void *p) {message("host",*static_cast<const RuleMessage*>(p));}
int main(int argc,char **argv) {
 ModSecurity ms; ms.setServerLogCb(cb,RuleMessageLogProperty);
 std::cout<<"{\"kind\":\"version\",\"value\":"<<q(ms.whoAmI())<<"}\n";
 RulesSet rs; int k=1;
 for(;k<argc && std::string(argv[k])!="--";++k) {
  std::ifstream f(argv[k]); if(!f) return 2;
  std::ostringstream b; b<<f.rdbuf(); int rc=rs.load(b.str().c_str(),argv[k]);
  std::cout<<"{\"kind\":\"load\",\"path\":"<<q(argv[k])<<",\"rc\":"<<rc<<",\"error\":"<<q(rs.getParserError())<<"}\n";
  if(rc<0) return 0; // Never execute a rejected ruleset.
 }
 for(++k;k<argc;++k) {
  std::cout<<"{\"kind\":\"begin\",\"method\":"<<q(argv[k])<<"}\n";
  Transaction tx(&ms,&rs,nullptr);
  int conn=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
  int uri=tx.processURI("/fruit",argv[k],"1.1");
  int headers=tx.processRequestHeaders();
  std::cout<<"{\"kind\":\"returns\",\"connection\":"<<conn<<",\"uri\":"<<uri<<",\"headers\":"<<headers<<"}\n";
  for(const auto &r:tx.m_rulesMessages) message("retained",r);
  std::cout<<"{\"kind\":\"end\"}\n";
 }
}

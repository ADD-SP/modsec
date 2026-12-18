#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iterator>
static void log_message(void *, const void *m) { std::cout << "log=" << static_cast<const char *>(m) << '\n'; }
int main(int argc, char **argv) {
 if(argc!=2) return 2;
 std::ifstream f(argv[1],std::ios::binary); if(!f) return 3;
 std::string s((std::istreambuf_iterator<char>(f)),{});
 modsecurity::ModSecurity engine; engine.setServerLogCb(log_message);
 std::cout << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules; int n=rules.load(s.c_str(),"ordinary-local");
 std::cout << "load=" << n << '\n';
 if(n<0) { std::cout << rules.getParserError(); return 0; }
 unsigned i=0;
 for(auto method:{"HEAD","GET","HEAD"}) {
  std::cout << "tx=" << ++i << " method=" << method << '\n';
  modsecurity::Transaction tx(&engine,&rules,nullptr);
  std::cout << "uri-result=" << tx.processURI("/fruit",method,"1.1") << '\n';
  size_t logged=0;
  for(int p=1;p<=5;++p) {
   std::cout << "stage=" << p << '\n';
   int r=0;
   if(p==3) tx.addResponseHeader("Content-Type","text/plain");
   if(p==4) tx.appendResponseBody(reinterpret_cast<const unsigned char *>("plum"),4);
   switch(p) {case 1:r=tx.processRequestHeaders();break; case 2:r=tx.processRequestBody();break; case 3:r=tx.processResponseHeaders(200,"HTTP/1.1");break; case 4:r=tx.processResponseBody();break; case 5:r=tx.processLogging();break;}
   modsecurity::ModSecurityIntervention iv{}; bool hit=tx.intervention(&iv);
   auto fruit=tx.m_collections.m_tx_collection->resolveFirst("fruit");
   std::cout << "result=" << r << " intervention=" << hit << " status=" << iv.status << " fruit=" << (fruit?*fruit:"<absent>") << '\n';
   size_t j=0; for(const auto &m:tx.m_rulesMessages) { if(j++>=logged) std::cout << "retained=" << m.log() << '\n'; }
   logged=tx.m_rulesMessages.size();
   if(iv.log) std::cout << "intervention-log=" << iv.log << '\n';
   if(iv.url) std::cout << "intervention-url=" << iv.url << '\n';
   free(iv.url);free(iv.log);
   if(hit) break;
  }
 }
}

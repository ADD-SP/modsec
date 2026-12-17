#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <iomanip>
#include <sstream>
#include <iterator>
std::string hex(const std::string &s) { std::ostringstream o; for(unsigned char c:s) o<<std::hex<<std::setfill('0')<<std::setw(2)<<unsigned(c); return o.str(); }
void quiet(void*, const void*) {}
int main(int argc,char**argv) {
 if(argc!=3) return 2;
 modsecurity::ModSecurity engine; engine.setServerLogCb(quiet);
 std::cerr<<engine.whoAmI()<<"\n";
 std::ifstream manifest(argv[1]); std::string path;
 while(std::getline(manifest,path)) {
  std::cout<<"FILE\t"<<path<<"\n"; modsecurity::RulesSet rules;
  std::ifstream f(path,std::ios::binary); std::string bytes((std::istreambuf_iterator<char>(f)),{});
  int loaded=std::string(argv[2])=="file"?rules.loadFromUri(path.c_str()):rules.load(bytes.c_str(),path);
  std::cout<<"LOAD\t"<<(loaded<0?"ERR":"OK")<<"\nNATIVE_LOAD_COUNT\t"<<loaded<<"\n";
  if(loaded<0){std::cout<<"ERROR\t"<<hex(rules.getParserError())<<"\n";continue;}
  const char* methods[]={"OPTIONS","GET","OPTIONS","POST","HEAD","GET","HEAD","HEAD"};
  const char* uris[]={"/pear","/pear","/pear","/pear","/quince","/quince","/plum","/quince"};
  for(int i=0;i<8;i++) {
   std::cout<<"TX\t"<<i<<"\t"<<methods[i]<<"\t"<<uris[i]<<"\n";
   modsecurity::Transaction tx(&engine,&rules,nullptr);
   for(int phase=0;phase<6;phase++) {
    int result=0;
    switch(phase) {
     case 0: result=tx.processConnection("127.0.0.1",2083,"127.0.0.1",80);break;
     case 1:
      std::cout<<"URI_RETURN\t"<<tx.processURI(uris[i],methods[i],"1.1")<<"\n";
      tx.addRequestHeader("Host","quince.invalid");
      result=tx.processRequestHeaders();break;
     case 2:result=tx.processRequestBody();break;
     case 3:tx.addResponseHeader("Content-Type","text/plain");result=tx.processResponseHeaders(200,"HTTP/1.1");break;
     case 4:result=tx.processResponseBody();break;
     case 5:result=tx.processLogging();break;
    }
    std::cout<<"RETURN\t"<<phase<<"\t"<<result<<"\nCOUNT\t"<<phase<<"\t"<<tx.m_rulesMessages.size()<<"\n";
    int j=0;
    for(const auto &m:tx.m_rulesMessages) {
     std::cout<<"MSG\t"<<phase<<"\t"<<j<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
     std::cout<<"ORIGIN\t"<<phase<<"\t"<<j<<"\t"<<hex(m.m_rule.getFileName())<<"\t"<<m.m_rule.getLineNumber()<<"\n";
     int k=0;for(const auto &tag:m.m_tags)std::cout<<"TAG\t"<<phase<<"\t"<<j<<"\t"<<k++<<"\t"<<hex(tag)<<"\n";
     j++;
    }
   }
  }
 }
}

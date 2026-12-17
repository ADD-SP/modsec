#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <sstream>
#include <iomanip>
std::string hx(const std::string&s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setw(2)<<std::setfill('0')<<(unsigned)c;return o.str();}
void quiet(void*,const void*){}
int main(int argc,char**argv){if(argc!=2)return 2;modsecurity::ModSecurity e;e.setServerLogCb(quiet);std::cerr<<e.whoAmI()<<"\n";std::ifstream f(argv[1]);std::string path;while(std::getline(f,path)){std::cout<<"FILE\t"<<path<<"\n";modsecurity::RulesSet r;int v=r.loadFromUri(path.c_str());std::cout<<"LOAD\t"<<(v<0?"ERR":"OK")<<"\n";std::cout<<"NATIVE_LOAD_COUNT\t"<<v<<"\n";if(v<0){std::cout<<"ERROR\t"<<hx(r.getParserError())<<"\n";continue;}int n=0;for(auto method:{"OPTIONS","GET","OPTIONS","POST"}){std::cout<<"TX\t"<<n++<<"\t"<<method<<"\n";modsecurity::Transaction t(&e,&r,nullptr);for(int stage=0;stage<6;stage++){int rc=0;switch(stage){case 0:rc=t.processConnection("127.0.0.1",2083,"127.0.0.1",80);break;case 1:std::cout<<"URI_RETURN\t"<<t.processURI("/pear",method,"1.1")<<"\n";t.addRequestHeader("Host","pear.invalid");rc=t.processRequestHeaders();break;case 2:rc=t.processRequestBody();break;case 3:t.addResponseHeader("Content-Type","text/plain");rc=t.processResponseHeaders(200,"HTTP/1.1");break;case 4:rc=t.processResponseBody();break;case 5:rc=t.processLogging();}
std::cout<<"RETURN\t"<<stage<<"\t"<<rc<<"\nCOUNT\t"<<stage<<"\t"<<t.m_rulesMessages.size()<<"\n";int j=0;for(const auto&m:t.m_rulesMessages){std::cout<<"MSG\t"<<stage<<"\t"<<j<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hx(m.m_message)<<"\t"<<hx(m.m_data)<<"\n";std::cout<<"ORIGIN\t"<<stage<<"\t"<<j<<"\t"<<hx(m.m_rule.getFileName())<<"\t"<<m.m_rule.getLineNumber()<<"\n";int k=0;for(const auto&tag:m.m_tags)std::cout<<"TAG\t"<<stage<<"\t"<<j<<"\t"<<k++<<"\t"<<hx(tag)<<"\n";j++;}}}}}


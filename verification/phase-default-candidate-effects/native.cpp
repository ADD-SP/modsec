// Public local API client. No traffic and no redirect is followed.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <fstream>
#include <cstdlib>
std::string hex(const std::string &s) {std::string o;for(unsigned char c:s){o+="0123456789abcdef"[c>>4];o+="0123456789abcdef"[c&15];}return o;}
void cb(void *,const void *p){auto &m=*static_cast<const modsecurity::RuleMessage*>(p);std::cout<<"S\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\n";}
void snap(modsecurity::Transaction &t,const std::string &s){
 std::cout<<"SNAP\t"<<s<<"\n";
 for(const std::string k:{"route","steps","selected","0","1","ready","order","after","body"}){auto v=t.m_collections.m_tx_collection->resolveFirst(k);std::cout<<"T\t"<<k<<"\t"<<(v?hex(*v):"-")<<"\n";}
 int i=0;for(auto &m:t.m_rulesMessages){std::cout<<"M\t"<<i++<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool f=true;for(auto &tag:m.m_tags){if(!f)std::cout<<",";std::cout<<hex(tag);f=false;}std::cout<<"\t"<<hex(m.m_rule.m_rev)<<"\t"<<hex(m.m_rule.m_ver)<<"\t"<<m.m_severity<<"\t"<<m.m_isDisruptive<<"\t"<<m.m_noAuditLog<<"\n";}
}
bool stage(modsecurity::Transaction &t,std::string s,int r){std::cout<<"R\t"<<s<<"\t"<<r<<"\n";modsecurity::ModSecurityIntervention it{};it.status=200;bool b=t.intervention(&it);std::cout<<"D\t"<<s<<"\t"<<b<<"\t"<<it.status<<"\t"<<(it.url?hex(it.url):"")<<"\n";std::cout<<"NATIVE_INTERVENTION_LOG\t"<<(it.log?hex(it.log):"")<<"\n";std::free(it.log);std::free(it.url);snap(t,s);return b;}
int main(int argc,char **argv){if(argc<2)return 2;modsecurity::ModSecurity e;std::cout<<"VERSION\t"<<e.whoAmI()<<"\n";e.setServerLogCb(cb,modsecurity::RuleMessageLogProperty);modsecurity::RulesSet r;int l=r.loadFromUri(argv[1]);std::cout<<"LOAD\t"<<(l>=0)<<"\t"<<l<<"\n";if(l<0){std::cout<<r.getParserError();return 1;}int n=0;for(auto method:{"GET","POST","GET"}){std::cout<<"TX\t"<<n++<<"\t"<<method<<"\n";modsecurity::Transaction t(&e,&r,nullptr);std::cout<<"CONNECTION\t"<<t.processConnection("127.0.0.1",12345,"127.0.0.1",8080)<<"\n";std::cout<<"URI\t"<<t.processURI(argc>2?argv[2]:"/library?notice=maple&NOTICE=birch",method,"1.1")<<"\n";t.addRequestHeader("Host","local.invalid");t.addRequestHeader("Content-Type","application/x-www-form-urlencoded");t.addRequestHeader("Content-Length",std::string(method)=="POST"?"12":"0");bool b=stage(t,"1",t.processRequestHeaders());if(!b){if(std::string(method)=="POST"){std::cout<<"APPEND\t"<<t.appendRequestBody((const unsigned char*)"note=",5)<<"\n";std::cout<<"APPEND\t"<<t.appendRequestBody((const unsigned char*)"juniper",7)<<"\n";}b=stage(t,"2",t.processRequestBody());}if(!b){t.addResponseHeader("Content-Type","text/plain");stage(t,"3",t.processResponseHeaders(200,"HTTP/1.1"));t.appendResponseBody((const unsigned char*)"catalog",7);stage(t,"4",t.processResponseBody());}stage(t,"5",t.processLogging());snap(t,"readback");}}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <iostream>
#include <iomanip>
void snap(const modsecurity::Transaction& tx,int n,const char* stage){
 std::cout<<"SNAP "<<n<<" "<<stage<<" "<<tx.m_rulesMessages.size()<<"\n";
 for(const auto&r:tx.m_rulesMessages){std::cout<<"REC "<<n<<" "<<stage<<" "<<r.m_rule.m_ruleId<<" [";bool sep=false;for(const auto&t:r.m_tags){if(sep)std::cout<<",";sep=true;std::cout<<std::quoted(t);}std::cout<<"]\n";
 std::cout<<"META phase="<<r.getPhase()<<" message="<<std::quoted(r.m_message)<<" data="<<std::quoted(r.m_data)<<" severity="<<r.m_severity<<"\n";}
}
int main(int argc,char**argv){if(argc!=2)return 2;modsecurity::ModSecurity ms;std::cout<<"VERSION "<<ms.whoAmI()<<"\n";modsecurity::RulesSet rs;int load=rs.loadFromUri(argv[1]);std::cout<<"LOAD "<<load<<" "<<std::quoted(rs.getParserError())<<"\n";if(load<0)return 0;
 const char*methods[]={"PUT","PATCH","PUT","PATCH","PUT","PUT"};const char*uris[]={"/quince","/nectarine","/quince","/quince","/quince","/nectarine"};
 for(int n=0;n<6;n++){modsecurity::Transaction tx(&ms,&rs,nullptr);snap(tx,n,"fresh");std::cout<<"URI "<<tx.processURI(uris[n],methods[n],"1.1")<<"\n";tx.addRequestHeader("Host","fruit.invalid");tx.addRequestHeader("X-Fruit",n==4?"medlar":"KumQuat");std::cout<<"HEADERS "<<tx.processRequestHeaders()<<"\n";snap(tx,n,"headers");std::cout<<"BODY "<<tx.processRequestBody()<<"\n";snap(tx,n,"body");}}

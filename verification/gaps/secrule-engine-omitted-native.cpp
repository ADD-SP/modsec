#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int main(){for(auto mode:{std::string("On"),std::string("ABSENT"),std::string("Off"),std::string("DetectionOnly"),std::string("Off\nSecRuleEngine On"),std::string("On\nSecRuleEngine Off")}){std::string s;if(mode!="ABSENT")s+="SecRuleEngine "+mode+"\n";s+=R"(SecRule REQUEST_METHOD "@streq GET" "id:91001,phase:1,pass,setvar:tx.fruit=pear,msg:'fruit matched'")";s+="\n";s+=R"(SecRule TX:fruit "@streq pear" "id:91002,phase:1,deny,status:421,msg:'fruit read back'")";ModSecurity ms;RulesSet rs;int n=rs.load(s.c_str());Transaction tx(&ms,&rs,"x",nullptr);tx.processURI("/fruit","GET","HTTP/1.1");tx.processRequestHeaders();ModSecurityIntervention i{};bool b=tx.intervention(&i);std::cout<<mode<<" load="<<n<<" intervention="<<b<<" status="<<i.status<<" messages="<<tx.m_rulesMessages.size()<<"\n";}}

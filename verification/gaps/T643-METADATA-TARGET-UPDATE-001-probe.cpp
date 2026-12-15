#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
using namespace modsecurity;
void run(const char* label, const std::string& rule, bool response) {
 ModSecurity ms; RulesSet rs; std::string cfg="SecRuleEngine On\n"+rule;
 int n=rs.load(cfg.c_str()); std::cout<<label<<" load="<<n;
 if(n<0){std::cout<<" err="<<rs.m_parserError.str()<<"\n";return;}
 Transaction tx(&ms,&rs,nullptr); tx.processURI("/fruit","GET","1.1"); tx.addRequestHeader("X-Fruit","apple"); auto a=tx.processRequestHeaders(); std::cout<<" req="<<a;
 if(response){tx.addResponseHeader("X-Fruit","apple"); auto b=tx.processResponseHeaders(200,"HTTP/1.1"); std::cout<<" req="<<a<<" res="<<b;}
 std::cout<<"\n";
}
int main(){std::cout<<"native="<<ModSecurity().whoAmI()<<"\n";
 run("protocol-direct","SecRule REQUEST_PROTOCOL \"@streq HTTP/1.1\" \"id:43101,phase:1,deny,status:431,msg:'proto'\"\n",false);
 run("protocol-update","SecRule REQUEST_METHOD \"@streq GET\" \"id:43102,phase:1,deny,status:432,msg:'proto'\"\nSecRuleUpdateTargetById 43102 \"REQUEST_PROTOCOL\"\n",false);
 run("fruit-direct","SecRule REQUEST_HEADERS:X-Fruit \"@streq apple\" \"id:43103,phase:1,deny,status:433,msg:'fruit'\"\n",false);
 run("fruit-update","SecRule REQUEST_METHOD \"@streq GET\" \"id:43104,phase:1,deny,status:434,msg:'fruit'\"\nSecRuleUpdateTargetById 43104 \"REQUEST_HEADERS:X-Fruit\"\n",false);
}

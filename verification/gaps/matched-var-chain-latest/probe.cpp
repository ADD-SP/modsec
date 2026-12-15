#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
using namespace modsecurity;
int main(int argc,char**argv){ ModSecurity ms; RulesSet rules; int n=rules.loadFromUri(argv[1]); std::cout<<"load="<<n<<"\n"; if(n<0)return 2; Transaction tx(&ms,&rules,nullptr); std::cout<<"uri="<<tx.processURI("/", "GET", "1.1")<<"\n"; tx.addRequestHeader("Fruit-One","apple"); tx.addRequestHeader("Fruit-Two","pear"); tx.processRequestHeaders(); ModSecurityIntervention it{}; std::cout << "intervention=" << tx.intervention(&it) << ",status=" << it.status << "\n"; return 0; }

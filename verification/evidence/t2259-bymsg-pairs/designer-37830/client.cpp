#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
int main(int argc,char **argv) {
    if(argc!=3) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    int n=rules.loadFromUri(argv[1]);
    if(n<0) {std::cout<<"LOAD\tERR\t"<<rules.getParserError()<<'\n'; return 0;}
    std::cout<<"LOAD\tOK\nNATIVE_COUNT\t"<<n<<'\n';
    std::ifstream inputs(argv[2]); std::string row;
    while(std::getline(inputs,row)) {
        std::istringstream in(row); std::string id,method,uri;
        std::getline(in,id,'\t'); std::getline(in,method,'\t'); std::getline(in,uri,'\t');
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
        int u=tx.processURI(uri.c_str(),method.c_str(),"1.1");
        std::cout<<"SETUP\t"<<id<<'\t'<<c<<'\t'<<u<<'\n';
        tx.addRequestHeader("Host","localhost");
        for(int phase=1;phase<=5;phase++) {
            if(phase==3)tx.addResponseHeader("Content-Type","text/plain");
            int r=0;
            switch(phase){case 1:r=tx.processRequestHeaders();break;case 2:r=tx.processRequestBody();break;case 3:r=tx.processResponseHeaders(200,"HTTP/1.1");break;case 4:r=tx.processResponseBody();break;case 5:r=tx.processLogging();break;}
            std::cout<<"RETURN\t"<<id<<'\t'<<phase<<'\t'<<r<<'\n';
            int i=0;
            for(const auto &m:tx.m_rulesMessages) std::cout<<"MSG\t"<<id<<'\t'<<phase<<'\t'<<i++<<'\t'<<m.m_rule.m_ruleId<<'\t'<<m.m_message<<'\t'<<m.m_data<<'\n';
        }
    }
}

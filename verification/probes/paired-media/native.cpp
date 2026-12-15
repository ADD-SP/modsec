#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <cstdlib>
static void snapshot(modsecurity::Transaction& tx,const char* stage,int rc) {
    modsecurity::ModSecurityIntervention it{}; it.status=200;
    bool active=tx.intervention(&it);
    std::cout<<"stage="<<stage<<" rc="<<rc<<" intervention="<<active<<" status="<<it.status<<" disruptive="<<it.disruptive<<" body_len="<<tx.getResponseBodyLength()<<" body="<<std::quoted(std::string(tx.getResponseBody(),tx.getResponseBodyLength()))<<"\n";
    if(it.url) free(it.url);
    if(it.log) free(it.log);
}
int main(int argc,char**argv) {
    if(argc!=3) return 2;
    modsecurity::ModSecurity engine;
    std::cout<<"version="<<engine.whoAmI()<<"\n";
    modsecurity::RulesSet rules;
    int loaded=rules.loadFromUri(argv[1]);
    std::cout<<"load="<<loaded<<" errors="<<rules.m_parserError.str()<<"\n";
    if(loaded<0) return 3;
    std::ifstream in(argv[2]); std::string line;
    while(std::getline(in,line)){
        std::istringstream row(line); std::string id,mime,body;
        std::getline(row,id,'\t'); std::getline(row,mime,'\t'); std::getline(row,body);
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        std::cout<<"case="<<id<<" mime="<<mime<<" original_len="<<body.size()<<" original="<<std::quoted(body)<<"\n";
        snapshot(tx,"connection",tx.processConnection("127.0.0.1",12345,"127.0.0.1",80));
        snapshot(tx,"uri",tx.processURI("/fruit","GET","1.1"));
        snapshot(tx,"p1",tx.processRequestHeaders());
        snapshot(tx,"p2",tx.processRequestBody());
        tx.addResponseHeader("Content-Type",mime);
        tx.addResponseHeader("Content-Length",std::to_string(body.size()));
        snapshot(tx,"p3",tx.processResponseHeaders(200,"HTTP/1.1"));
        snapshot(tx,"append",tx.appendResponseBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()));
        snapshot(tx,"p4",tx.processResponseBody());
        snapshot(tx,"p5",tx.processLogging());
        for(const auto& rm:tx.m_rulesMessages) {
            std::cout<<"marker id="<<rm.m_rule.m_ruleId<<" msg="<<std::quoted(rm.m_message)<<" data="<<std::quoted(rm.m_data)<<" tags=";
            for(const auto& tag:rm.m_tags) std::cout<<std::quoted(tag);
            std::cout<<"\n";
        }
        std::cout<<"original_after="<<std::quoted(body)<<"\n";
    }
}

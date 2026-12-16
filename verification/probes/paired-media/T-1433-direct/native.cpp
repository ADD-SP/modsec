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
static void poll(modsecurity::Transaction& tx,const char* label) {
    modsecurity::ModSecurityIntervention it{}; it.status=200;
    bool active=tx.intervention(&it);
    std::cout<<" poll="<<label<<" active="<<active<<" status="<<it.status<<" disruptive="<<it.disruptive<<" log="<<std::quoted(it.log?it.log:"")<<"\n";
    free(it.url); free(it.log);
}
static void snapshot(modsecurity::Transaction& tx,const char* stage,int rc,bool polling) {
    auto length=tx.getResponseBodyLength();
    std::string body; const char* retained=tx.getResponseBody(); if(length) body.assign(retained,length); free(const_cast<char*>(retained));
    std::cout<<"stage="<<stage<<" rc="<<rc<<" managed_len="<<length<<" managed="<<std::quoted(body)<<" messages="<<tx.m_rulesMessages.size()<<"\n";
    for(const auto& rm:tx.m_rulesMessages) std::cout<<" marker id="<<rm.m_rule.m_ruleId<<" msg="<<std::quoted(rm.m_message)<<" data="<<std::quoted(rm.m_data)<<"\n";
    if(polling) {poll(tx,stage);poll(tx,"repeat");}
}
int main(int argc,char**argv) {
    if(argc!=4) return 2;
    std::string mode=argv[3];
    if(mode!="each" && mode!="defer-p4" && mode!="defer-p5") return 2;
    modsecurity::ModSecurity engine;
    std::cout<<"version="<<engine.whoAmI()<<" mode="<<mode<<"\n";
    modsecurity::RulesSet rules;
    int loaded=rules.loadFromUri(argv[1]);
    std::cout<<"load="<<loaded<<" errors="<<rules.m_parserError.str()<<"\n";
    if(loaded<0) return 3;
    std::ifstream in(argv[2]); if(!in) return 4;
    std::string line;
    while(std::getline(in,line)){
        std::istringstream row(line); std::string id,mime,body;
        std::getline(row,id,'\t'); std::getline(row,mime,'\t'); std::getline(row,body);
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        bool each=mode=="each";
        std::cout<<"case="<<id<<" mime="<<mime<<" host_len="<<body.size()<<" host="<<std::quoted(body)<<"\n";
        snapshot(tx,"connection",tx.processConnection("127.0.0.1",12345,"127.0.0.1",80),each);
        snapshot(tx,"uri",tx.processURI("/fruit","GET","1.1"),each);
        snapshot(tx,"p1",tx.processRequestHeaders(),each);
        snapshot(tx,"p2",tx.processRequestBody(),each);
        tx.addResponseHeader("Content-Type",mime);
        tx.addResponseHeader("Content-Length",std::to_string(body.size()));
        snapshot(tx,"p3",tx.processResponseHeaders(200,"HTTP/1.1"),each);
        if(id.find("no-append") == std::string::npos) {
            snapshot(tx,"append",tx.appendResponseBody(reinterpret_cast<const unsigned char*>(body.data()),body.size()),each);
        } else {
            std::cout<<"stage=append-skipped reason=no-input\n";
        }
        snapshot(tx,"p4",tx.processResponseBody(),each || mode=="defer-p4");
        snapshot(tx,"p5",tx.processLogging(),true);
        std::cout<<"host_after="<<std::quoted(body)<<"\n";
    }
}

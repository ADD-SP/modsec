#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <algorithm>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

std::vector<std::string> split(const std::string &s, char sep) {
    std::vector<std::string> out;
    size_t a=0;
    for (;;) {
        auto b=s.find(sep,a);
        if (b==std::string::npos) {out.push_back(s.substr(a)); break;}
        out.push_back(s.substr(a,b-a)); a=b+1;
    }
    return out;
}
template<typename V> void readback(V &v, const char *name) {
    std::vector<const modsecurity::VariableValue *> values;
    v.resolve(&values);
    std::vector<std::string> rows;
    for (auto value:values) {
        rows.push_back(value->getKey()+"="+value->getValue());
        delete value; // resolve returns owned copies, as in upstream consumers.
    }
    std::sort(rows.begin(),rows.end()); // only readback order is normalized.
    std::cout<<"READ\t"<<name<<"\t"<<rows.size();
    for (auto &r:rows) std::cout<<"\t"<<r;
    std::cout<<"\n";
}
int main(int argc,char **argv) {
    if (argc!=4) {std::cerr<<"usage: native CONFIG transactions.tsv get|post|response\n"; return 2;}
    modsecurity::ModSecurity engine;
    std::cout<<"VERSION\t"<<engine.whoAmI()<<"\n";
    modsecurity::RulesSet rules;
    auto loaded=rules.loadFromUri(argv[1]);
    std::cout<<"LOAD\t"<<loaded<<"\t"<<rules.getParserError()<<"\n";
    if (loaded<0) return 1;
    std::ifstream input(argv[2]); std::string line; std::getline(input,line);
    std::string mode=argv[3];
    while(std::getline(input,line)) {
        auto c=split(line,'\t'); if(c.size()!=4) return 3;
        std::cout<<"CASE\t"<<c[0]<<"\n";
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        std::cout<<"CONNECT\t"<<tx.processConnection("127.0.0.1",42000,"127.0.0.1",80)<<"\n";
        std::string uri=mode=="get"?c[1]:"/fruit";
        std::cout<<"URI\t"<<tx.processURI(uri.c_str(),mode=="post"?"POST":"GET","1.1")<<"\n";
        if(mode=="post") tx.addRequestHeader("Content-Type","application/x-www-form-urlencoded");
        std::cout<<"PHASE1\t"<<tx.processRequestHeaders()<<"\n";
        if(mode=="post") {
            std::cout<<"APPEND\t"<<tx.appendRequestBody(reinterpret_cast<const unsigned char *>(c[2].data()),c[2].size())<<"\n";
            std::cout<<"PHASE2\t"<<tx.processRequestBody()<<"\n";
        }
        if(mode=="response") {
            std::cout<<"PHASE2\t"<<tx.processRequestBody()<<"\n";
            if(!c[3].empty()) for(auto &field:split(c[3],'&')) {
                auto kv=split(field,'=');
                std::cout<<"ADDRESPONSE\t"<<tx.addResponseHeader(kv[0],kv[1])<<"\n";
            }
            std::cout<<"PHASE3\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
        }
        // No intervention() is queried: all rules are pass/log only.
        for(auto &m:tx.m_rulesMessages) std::cout<<"MATCH\t"<<m.m_rule.m_ruleId<<"\t"<<m.m_message<<"\t"<<m.m_data<<"\n";
        readback(tx.m_variableArgs,"ARGS"); readback(tx.m_variableArgsGet,"ARGS_GET");
        readback(tx.m_variableArgsPost,"ARGS_POST"); readback(tx.m_variableArgsNames,"ARGS_NAMES");
        readback(tx.m_variableArgsGetNames,"ARGS_GET_NAMES"); readback(tx.m_variableArgsPostNames,"ARGS_POST_NAMES");
        readback(tx.m_variableResponseHeaders,"RESPONSE_HEADERS"); readback(tx.m_variableResponseHeadersNames,"RESPONSE_HEADERS_NAMES");
    }
}

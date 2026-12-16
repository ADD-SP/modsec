#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/collection/collection.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
static std::vector<std::string> split(const std::string& s, char sep) {
    std::vector<std::string> v; std::istringstream in(s); std::string x;
    while (std::getline(in,x,sep)) v.push_back(x);
    return v;
}
static std::string hex(const std::string& s) {
    static const char* digits="0123456789abcdef"; std::string r;
    for (unsigned char c:s) { r+=digits[c>>4]; r+=digits[c&15]; }
    return r;
}
static void attach(modsecurity::Transaction& tx,const std::string& hs) {
    if (hs=="-") return;
    for (const auto& h:split(hs,';')) {
        auto i=h.find('=');
        std::cout<<"CALL\taddResponseHeader\t"<<tx.addResponseHeader(h.substr(0,i),h.substr(i+1))<<"\n";
    }
}
static void snapshot(modsecurity::Transaction& tx,const std::string& name,int repeat,int phase,int rc) {
    std::cout<<"SNAP\t"<<repeat<<'\t'<<name<<'\t'<<phase<<'\t'<<rc<<"\n";
    for (const auto& m:tx.m_rulesMessages)
        std::cout<<"MSG\t"<<m.m_rule.m_ruleId<<'\t'<<hex(m.m_message)<<'\t'<<hex(m.m_data)<<"\n";
    for (int p=1;p<=3;++p) for (const char* label:{"value","name","quince","lychee","empty"}) {
        std::string key=std::string(label)+"_p"+std::to_string(p);
        auto value=tx.m_collections.m_tx_collection->resolveFirst(key);
        std::cout<<"TX\t"<<key<<'\t'<<(value?"present":"missing")<<'\t'<<(value?hex(*value):"")<<"\n";
    }
    std::cout<<"END\n";
}
int main(int argc,char** argv) {
    if (argc!=3) { std::cerr<<"usage: client CONFIG CASES.tsv\n"; return 2; }
    modsecurity::ModSecurity ms; modsecurity::RulesSet rules;
    std::cout<<"VERSION\t"<<ms.whoAmI()<<"\n";
    std::ifstream conf(argv[1]); std::stringstream source; source<<conf.rdbuf();
    if (!conf || source.str().empty()) return 3;
    int loaded=rules.load(source.str().c_str());
    std::cout<<"LOAD\t"<<loaded<<'\t'<<hex(rules.getParserError())<<"\n";
    if (loaded<0) return 4;
    std::ifstream cases(argv[2]); std::string line; std::getline(cases,line);
    std::vector<std::vector<std::string>> rows;
    while (std::getline(cases,line)) rows.push_back(split(line,'\t'));
    for (int repeat=1;repeat<=2;++repeat) for(const auto& r:rows) {
        if (r.size()!=3) return 5;
        modsecurity::Transaction tx(&ms,&rules,nullptr);
        std::cout<<"CASE\t"<<repeat<<'\t'<<r[0]<<'\t'<<tx.m_id<<"\n";
        std::cout<<"CALL\tprocessConnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
        std::cout<<"CALL\tprocessURI\t"<<tx.processURI("/orchard/quince","PATCH","1.1")<<"\n";
        std::cout<<"CALL\taddRequestHeader\t"<<tx.addRequestHeader("Host","orchard.invalid")<<"\n";
        if(r[1]=="pre") attach(tx,r[2]);
        snapshot(tx,r[0],repeat,1,tx.processRequestHeaders());
        if(r[1]=="between") attach(tx,r[2]);
        snapshot(tx,r[0],repeat,2,tx.processRequestBody());
        snapshot(tx,r[0],repeat,3,tx.processResponseHeaders(200,"HTTP/1.1"));
    }
}

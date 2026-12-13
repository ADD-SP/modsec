#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <yajl/yajl_tree.h>
#include <yajl/yajl_gen.h>
#include <iostream>
#include <memory>
#include <string>
#include <cstring>
#include <stdexcept>
#include <vector>

using namespace modsecurity;
static void log_cb(void *, const void *) {}
static yajl_val get(yajl_val v, const char *key) {
    return yajl_tree_get(v, (const char *[]){key, nullptr}, yajl_t_any);
}
static std::string str(yajl_val v, const char *key, const char *fallback) {
    auto x=get(v,key); return x && YAJL_IS_STRING(x) ? x->u.string : fallback;
}
static long number(yajl_val v,const char *key,long d) {
    auto x=get(v,key); return x && YAJL_IS_INTEGER(x) ? x->u.number.i : d;
}
static std::string dump(yajl_gen g) {
    const unsigned char *p=nullptr; size_t n=0; yajl_gen_get_buf(g,&p,&n); return std::string((const char*)p,n);
}
static std::string quote(const std::string &s) { auto g=yajl_gen_alloc(nullptr); yajl_gen_string(g,(const unsigned char*)s.data(),s.size()); auto r=dump(g); yajl_gen_free(g); return r; }
static void emit(yajl_gen g,const char *k,const std::string &s) { yajl_gen_string(g,(const unsigned char*)k,strlen(k)); yajl_gen_string(g,(const unsigned char*)s.data(),s.size()); }
static void process(yajl_val c) {
    std::string out; auto g=yajl_gen_alloc(nullptr); yajl_gen_map_open(g);
    auto rules=get(c,"rules"); std::string ruleText;
    if (rules && YAJL_IS_STRING(rules)) ruleText=rules->u.string;
    else if (rules && YAJL_IS_ARRAY(rules)) { for(size_t i=0;i<rules->u.array.len;i++){auto b=rules->u.array.values[i]; if(!YAJL_IS_INTEGER(b)||b->u.number.i<0||b->u.number.i>255) throw std::runtime_error("invalid rules byte array"); ruleText.push_back((char)b->u.number.i);} }
    else throw std::runtime_error("rules must be string or byte array");
    ModSecurity ms; ms.setConnectorInformation("Slate/1"); ms.setServerLogCb(log_cb);
    RulesSet rs; int loaded=rs.load(ruleText.c_str());
    yajl_gen_string(g,(const unsigned char*)"load",4); yajl_gen_string(g,(const unsigned char*)(loaded==1?"accept":"reject"),loaded==1?6:6);
    emit(g,"reason",loaded==1?"":rs.getParserError());
    out = "{\"load\":" + quote(loaded==1?"accept":"reject") + ",\"reason\":" + quote(loaded==1?"":rs.getParserError()) + ",\"transactions\":[";
    auto txs=get(c,"transactions");
    if(txs && YAJL_IS_ARRAY(txs)) for(size_t i=0;i<txs->u.array.len;i++) {
      auto t=txs->u.array.values[i]; auto txg=yajl_gen_alloc(nullptr); yajl_gen_map_open(txg);
      if(loaded==1) {
        Transaction tx(&ms,&rs,nullptr);
        int conn=tx.processConnection(str(t,"client_ip","127.0.0.1").c_str(),number(t,"client_port",12345),str(t,"server_ip","127.0.0.1").c_str(),number(t,"server_port",80));
        int uri=tx.processURI(str(t,"uri","/").c_str(),str(t,"method","GET").c_str(),str(t,"version","1.1").c_str());
        auto headers=get(t,"request_headers"); if(headers&&YAJL_IS_ARRAY(headers)) for(size_t h=0;h<headers->u.array.len;h++){auto pair=headers->u.array.values[h];if(!YAJL_IS_ARRAY(pair)||pair->u.array.len!=2) throw std::runtime_error("unsupported header");tx.addRequestHeader(pair->u.array.values[0]->u.string,pair->u.array.values[1]->u.string);}
        int rh=tx.processRequestHeaders(); int rb=tx.processRequestBody(); int sh=tx.processResponseHeaders(number(t,"status",200),str(t,"protocol","HTTP/1.1")); int sb=tx.processResponseBody(); int lg=tx.processLogging();
        yajl_gen_string(txg,(const unsigned char*)"returns",7); yajl_gen_array_open(txg); for(int v:{conn,uri,rh,rb,sh,sb,lg}) yajl_gen_integer(txg,v); yajl_gen_array_close(txg);
        emit(txg,"audit",tx.toJSON(0));
      } else emit(txg,"error",rs.getParserError());
      yajl_gen_map_close(txg); if(i) out+=","; out+=dump(txg); yajl_gen_clear(txg); yajl_gen_free(txg);
    }
    out+="]}"; std::cout<<out<<"\n"; yajl_gen_clear(g); yajl_gen_free(g);
}
int main(){
 if(std::string(MODSECURITY_VERSION)!="3.0.17"){std::cerr<<"wrong ModSecurity headers\n";return 2;}
 std::string line; while(std::getline(std::cin,line)){ auto tree=yajl_tree_parse(line.c_str(),nullptr,0); if(!tree){std::cout<<"{\"error\":\"invalid JSON\"}\n";continue;} try{process(tree);}catch(const std::exception&e){std::cout<<"{\"error\":"<<'"'<<e.what()<<'"'<<"}\n";} yajl_tree_free(tree); }
}

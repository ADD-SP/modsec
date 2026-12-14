#include <array>
#include <cstring>
// Execute generated v1 JSONL cases against the installed public v3 API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <yajl/yajl_tree.h>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>

static std::vector<std::string> logs;
static void log_cb(void *, const void *message) {
  logs.emplace_back(message ? "server-log" : "empty-log");
}
static yajl_val field(yajl_val v, const char *key) { const char *path[]={key,nullptr}; return yajl_tree_get(v,path,yajl_t_any); }
static std::string str(yajl_val v, const char *key, const char *fallback="") {
  auto x=field(v,key); return x && YAJL_IS_STRING(x) ? std::string(YAJL_GET_STRING(x)) : fallback;
}
int main(int argc,char **argv) {
  if(argc!=2){std::cerr<<"usage: reference-batch cases.jsonl\n";return 2;}
  std::ifstream in(argv[1]); std::string line; unsigned n=0;
  while(std::getline(in,line)) {
    char err[256]{}; yajl_val root=yajl_tree_parse(line.c_str(),err,sizeof err);
    if(!root){std::cerr<<"invalid JSONL: "<<err<<"\n";return 2;}
    const auto rules_text=str(root,"rules");
    const auto id=str(root,"id");
    const auto path="/tmp/juniper-batch-"+std::to_string(n)+".rules";
    {std::ofstream f(path); f<<rules_text;}
    modsecurity::ModSecurity engine; engine.setServerLogCb(log_cb);
    modsecurity::RulesSet rules; const int loaded=rules.loadFromUri(path.c_str());
    std::cout<<id<<"\tload="<<(loaded>=0?"accepted":"rejected");
    if(loaded>=0) {
      auto txs=field(root,"transactions");
      for(size_t ti=0;txs&&YAJL_IS_ARRAY(txs)&&ti<YAJL_GET_ARRAY(txs)->len;++ti) {
        auto t=YAJL_GET_ARRAY(txs)->values[ti]; logs.clear();
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
        auto uri=str(t,"uri","/"); auto method=str(t,"method","GET");
        tx.processURI(uri.c_str(),method.c_str(),"HTTP/1.1");
        auto headers=field(t,"request_headers");
        if(headers&&YAJL_IS_ARRAY(headers)) for(size_t h=0;h<YAJL_GET_ARRAY(headers)->len;++h){auto pair=YAJL_GET_ARRAY(headers)->values[h]; if(YAJL_IS_ARRAY(pair)&&YAJL_GET_ARRAY(pair)->len==2) tx.addRequestHeader(YAJL_GET_STRING(YAJL_GET_ARRAY(pair)->values[0]),YAJL_GET_STRING(YAJL_GET_ARRAY(pair)->values[1]));}
        tx.processRequestHeaders();
        auto bodies=field(t,"request_body"); if(bodies&&YAJL_IS_ARRAY(bodies)) for(size_t b=0;b<YAJL_GET_ARRAY(bodies)->len;++b){auto s=YAJL_GET_STRING(YAJL_GET_ARRAY(bodies)->values[b]);tx.appendRequestBody(reinterpret_cast<const unsigned char*>(s),strlen(s));}
        tx.processRequestBody();
        auto status=field(t,"status"); int code=status&&YAJL_IS_NUMBER(status)?YAJL_GET_INTEGER(status):200;
        tx.processResponseHeaders(code,"HTTP/1.1");
        auto rh=field(t,"response_headers"); if(rh&&YAJL_IS_ARRAY(rh)) for(size_t h=0;h<YAJL_GET_ARRAY(rh)->len;++h){auto p=YAJL_GET_ARRAY(rh)->values[h];if(YAJL_IS_ARRAY(p)&&YAJL_GET_ARRAY(p)->len==2) tx.addResponseHeader(YAJL_GET_STRING(YAJL_GET_ARRAY(p)->values[0]),YAJL_GET_STRING(YAJL_GET_ARRAY(p)->values[1]));}
        tx.processResponseBody(); modsecurity::ModSecurityIntervention it{}; bool intervened=tx.intervention(&it); tx.processLogging();
        std::cout<<"\ttx"<<ti<<"="<<(intervened?it.status:0)<<" logs="<<logs.size();
        if(intervened) modsecurity::intervention::clean(&it);
        for(const auto &entry:logs) std::cout<<" log{"<<entry<<"}";
      }
    }
    std::cout<<"\n"; yajl_tree_free(root); ++n;
  }
}

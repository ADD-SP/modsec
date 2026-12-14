#include <array>
#include <algorithm>
#include <cstring>
// Execute generated v1 JSONL cases against the installed public v3 API.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <set>
#include <yajl/yajl_tree.h>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <string>
#include <cctype>
#include <vector>

static std::vector<int64_t> matched_rule_ids;
static void log_cb(void *, const void *message) {
  if (!message) return;
  const auto *rule_message = static_cast<const modsecurity::RuleMessage *>(message);
  matched_rule_ids.push_back(rule_message->m_rule.m_ruleId);
}
// ModSecurity's public intervention log is a textual diagnostic containing
// the rule metadata. Extract its explicit id field; never infer it from order.
static bool logged_rule_id(const char *log, int64_t &id) {
  if (!log) return false;
  std::string text(log);
  auto key = text.find("id");
  while (key != std::string::npos) {
    auto p = key + 2;
    while (p < text.size() && !std::isdigit(static_cast<unsigned char>(text[p]))) ++p;
    if (p < text.size()) {
      try { id = std::stoll(text.substr(p)); return true; } catch (...) { return false; }
    }
    key = text.find("id", key + 2);
  }
  return false;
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
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(log_cb, modsecurity::RuleMessageLogProperty);
    modsecurity::RulesSet rules; const int loaded=rules.load(rules_text.c_str());
    std::cout<<id<<"\tload="<<(loaded>=0?"accepted":"rejected");
    if(loaded>=0) {
      auto txs=field(root,"transactions");
      for(size_t ti=0;txs&&YAJL_IS_ARRAY(txs)&&ti<YAJL_GET_ARRAY(txs)->len;++ti) {
        auto t=YAJL_GET_ARRAY(txs)->values[ti]; matched_rule_ids.clear();
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
        auto uri=str(t,"uri","/"); auto method=str(t,"method","GET");
        tx.processURI(uri.c_str(),method.c_str(),"HTTP/1.1");
        auto headers=field(t,"request_headers");
        if(headers&&YAJL_IS_ARRAY(headers)) for(size_t h=0;h<YAJL_GET_ARRAY(headers)->len;++h){auto pair=YAJL_GET_ARRAY(headers)->values[h]; if(YAJL_IS_ARRAY(pair)&&YAJL_GET_ARRAY(pair)->len==2) tx.addRequestHeader(YAJL_GET_STRING(YAJL_GET_ARRAY(pair)->values[0]),YAJL_GET_STRING(YAJL_GET_ARRAY(pair)->values[1]));}
        int observed_intervention_status = 0;
        auto observe=[&](const char *stage) { modsecurity::ModSecurityIntervention it{}; bool hit=tx.intervention(&it); if(hit) { observed_intervention_status=it.status; std::cout<<"\t"<<stage<<"_intervention="<<it.status<<",rule="<<(it.log?it.log:"(no log)"); int64_t rid=0; if(logged_rule_id(it.log,rid)) { matched_rule_ids.push_back(rid); std::cout<<",id="<<rid; } else { std::cerr<<id<<" "<<stage<<" intervention has no parseable id field\n"; std::exit(1); } modsecurity::intervention::free(&it); } };
        observe("connection");
        tx.processRequestHeaders(); observe("request_headers");
        auto bodies=field(t,"request_body"); if(bodies&&YAJL_IS_ARRAY(bodies)) for(size_t b=0;b<YAJL_GET_ARRAY(bodies)->len;++b){auto s=YAJL_GET_STRING(YAJL_GET_ARRAY(bodies)->values[b]);tx.appendRequestBody(reinterpret_cast<const unsigned char*>(s),strlen(s));}
        tx.processRequestBody(); observe("request_body");
        auto status=field(t,"status"); int code=status&&YAJL_IS_NUMBER(status)?YAJL_GET_INTEGER(status):200;
        auto rh=field(t,"response_headers"); if(rh&&YAJL_IS_ARRAY(rh)) for(size_t h=0;h<YAJL_GET_ARRAY(rh)->len;++h){auto p=YAJL_GET_ARRAY(rh)->values[h];if(YAJL_IS_ARRAY(p)&&YAJL_GET_ARRAY(p)->len==2) tx.addResponseHeader(YAJL_GET_STRING(YAJL_GET_ARRAY(p)->values[0]),YAJL_GET_STRING(YAJL_GET_ARRAY(p)->values[1]));}
        tx.processResponseHeaders(code,"HTTP/1.1"); observe("response_headers");
        tx.processResponseBody(); observe("response_body"); tx.processLogging(); modsecurity::ModSecurityIntervention it{}; bool intervened=tx.intervention(&it);
        std::cout<<"\ttx"<<ti<<"="<<(intervened?it.status:observed_intervention_status)<<" matched=";
        for (size_t i=0; i<matched_rule_ids.size(); ++i) {
          if (i) std::cout << ',';
          std::cout << matched_rule_ids[i];
        }
        auto expected=field(t,"expected_rule_ids");
        if (expected && YAJL_IS_ARRAY(expected)) {
          std::set<int64_t> got(matched_rule_ids.begin(), matched_rule_ids.end());
          std::set<int64_t> want;
          for(size_t i=0;i<YAJL_GET_ARRAY(expected)->len;++i) {
            auto value=YAJL_GET_ARRAY(expected)->values[i];
            if(!YAJL_IS_NUMBER(value)) { std::cerr<<"expected_rule_ids must be numeric\n"; return 2; }
            want.insert(YAJL_GET_INTEGER(value));
          }
          if(got != want) {
            std::cerr<<id<<" tx"<<ti<<" expected rule IDs differ; got=";
            for(auto rule_id:got) std::cerr<<rule_id<<',';
            std::cerr<<" expected=";
            for(auto rule_id:want) std::cerr<<rule_id<<',';
            std::cerr<<'\n'; return 1;
          }
        }
        auto contains_expected=field(t,"expected_contains_rule_ids");
        if (contains_expected && YAJL_IS_ARRAY(contains_expected)) {
          for(size_t i=0;i<YAJL_GET_ARRAY(contains_expected)->len;++i) {
            auto value=YAJL_GET_ARRAY(contains_expected)->values[i];
            if(!YAJL_IS_NUMBER(value)) { std::cerr<<"expected_contains_rule_ids must be numeric\n"; return 2; }
            auto wanted=YAJL_GET_INTEGER(value);
            if(std::find(matched_rule_ids.begin(),matched_rule_ids.end(),wanted)==matched_rule_ids.end()) {
              std::cerr<<id<<" tx"<<ti<<" missing expected rule ID "<<wanted<<'\n'; return 1;
            }
          }
        }
        auto absent_expected=field(t,"expected_absent_rule_ids");
        if (absent_expected && YAJL_IS_ARRAY(absent_expected)) {
          for(size_t i=0;i<YAJL_GET_ARRAY(absent_expected)->len;++i) {
            auto value=YAJL_GET_ARRAY(absent_expected)->values[i];
            if(!YAJL_IS_NUMBER(value)) { std::cerr<<"expected_absent_rule_ids must be numeric\n"; return 2; }
            auto unwanted=YAJL_GET_INTEGER(value);
            if(std::find(matched_rule_ids.begin(),matched_rule_ids.end(),unwanted)!=matched_rule_ids.end()) {
              std::cerr<<id<<" tx"<<ti<<" unexpectedly matched rule ID "<<unwanted<<'\n'; return 1;
            }
          }
        }
        auto expected_status=field(t,"expected_intervention_status");
        if (expected_status && YAJL_IS_NUMBER(expected_status)) {
          const int wanted=YAJL_GET_INTEGER(expected_status);
          const int got=intervened ? it.status : observed_intervention_status;
          if (got != wanted) {
            std::cerr<<id<<" tx"<<ti<<" expected intervention status "<<wanted<<" but got "<<got<<'\n';
            return 1;
          }
        }
        if(intervened) modsecurity::intervention::clean(&it);
      }
    }
    std::cout<<"\n"; yajl_tree_free(root); ++n;
  }
}

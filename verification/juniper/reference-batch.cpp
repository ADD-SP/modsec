// Public-API generator self-test only; this is not a differential comparator.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <yajl/yajl_tree.h>
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <iostream>
#include <set>
#include <sstream>
#include <string>
#include <vector>

struct RuleObservation { size_t ordinal; int64_t id; };
static std::vector<RuleObservation> *active_rules;
static void log_cb(void *, const void *message) {
  if (message && active_rules) {
    const auto *m = static_cast<const modsecurity::RuleMessage *>(message);
    active_rules->push_back({active_rules->size(), m->m_rule.m_ruleId});
  }
}
static yajl_val field(yajl_val v, const char *key) { const char *p[]={key,nullptr}; return yajl_tree_get(v,p,yajl_t_any); }
static bool is_array(yajl_val v) { return v && YAJL_IS_ARRAY(v); }
static bool fail(const std::string &why) { std::cerr << "invalid input: " << why << '\n'; return false; }
static std::string quote(const char *s) {
  std::ostringstream o; o << '"';
  for (const unsigned char *p=reinterpret_cast<const unsigned char *>(s ? s : ""); *p; ++p) {
    if (*p=='"' || *p=='\\') o << '\\' << char(*p);
    else if (*p=='\n') o << "\\n"; else if (*p=='\r') o << "\\r"; else if (*p=='\t') o << "\\t";
    else if (*p<32) o << '?'; else o << char(*p);
  }
  o << '"'; return o.str();
}
static bool string_field(yajl_val o,const char *name,const std::string &fallback,std::string &out) {
  auto v=field(o,name); if (!v) {out=fallback;return true;} if (!YAJL_IS_STRING(v)) return false; out=YAJL_GET_STRING(v); return true;
}
static bool pairs(yajl_val v, std::vector<std::pair<std::string,std::string>>& out) {
  if (!v) return true;
  if (!YAJL_IS_ARRAY(v)) return false;
  for(size_t i=0;i<YAJL_GET_ARRAY(v)->len;++i) { auto a=YAJL_GET_ARRAY(v)->values[i];
    if(!YAJL_IS_ARRAY(a)||YAJL_GET_ARRAY(a)->len!=2) return false;
    auto x=YAJL_GET_ARRAY(a)->values[0], y=YAJL_GET_ARRAY(a)->values[1];
    if(!YAJL_IS_STRING(x)||!YAJL_IS_STRING(y)) return false;
    out.emplace_back(YAJL_GET_STRING(x),YAJL_GET_STRING(y)); }
  return true;
}
static bool strings(yajl_val v,std::vector<std::string>& out) {
  if(!v)return true;
  if(!YAJL_IS_ARRAY(v))return false;
  for(size_t i=0;i<YAJL_GET_ARRAY(v)->len;++i){auto x=YAJL_GET_ARRAY(v)->values[i];if(!YAJL_IS_STRING(x))return false;out.emplace_back(YAJL_GET_STRING(x));} return true;
}
static bool ids(yajl_val v,std::vector<int64_t>& out) {
  if(!v)return true;
  if(!YAJL_IS_ARRAY(v))return false;
  for(size_t i=0;i<YAJL_GET_ARRAY(v)->len;++i){auto x=YAJL_GET_ARRAY(v)->values[i];if(!YAJL_IS_NUMBER(x))return false;out.push_back(YAJL_GET_INTEGER(x));}return true;
}
// Extract only structured ruleId fields from the transaction audit schema.
// Text and message wording are deliberately never inspected.
static std::vector<int64_t> audit_rule_ids(yajl_val audit) {
  std::vector<int64_t> out;
  auto tx=field(audit,"transaction"); if(!YAJL_IS_OBJECT(tx)) return out;
    auto messages=field(tx,"messages"); if(!is_array(messages)) return out;
    for(size_t j=0;j<YAJL_GET_ARRAY(messages)->len;++j) {
      auto details=field(YAJL_GET_ARRAY(messages)->values[j],"details");
      auto id=field(details,"ruleId"); if(!id) continue;
      if(YAJL_IS_NUMBER(id)) out.push_back(YAJL_GET_INTEGER(id));
      else if(YAJL_IS_STRING(id)) {
        const char *s=YAJL_GET_STRING(id); int64_t value=0;
        if(!s || !*s) continue;
        bool valid=true; for(const char *p=s;*p;++p) { if(*p<'0'||*p>'9'){valid=false;break;} int digit=*p-'0'; if(value>(INT64_MAX-digit)/10){valid=false;break;} value=value*10+digit; }
        if(valid) out.push_back(value);
      }
    }
  return out;
}
int main(int argc,char **argv) {
  if(argc!=2){std::cerr<<"usage: reference-batch cases.jsonl\n";return 2;}
  std::ifstream in(argv[1]); if(!in){std::cerr<<"cannot open input\n";return 2;}
  modsecurity::ModSecurity engine; engine.setServerLogCb(log_cb,modsecurity::RuleMessageLogProperty);
  std::string line; size_t row=0, checked=0, observed_only=0, rejected=0;
  while(std::getline(in,line)) {
    ++row; char err[256]{}; yajl_val root=yajl_tree_parse(line.c_str(),err,sizeof err);
    if(!root){std::cerr<<"invalid JSONL row "<<row<<": "<<err<<'\n';return 2;}
    auto version=field(root,"v"), rid=field(root,"id"), r=field(root,"rules"), txs=field(root,"transactions");
    if(!YAJL_IS_OBJECT(root)||!version||!YAJL_IS_NUMBER(version)||YAJL_GET_INTEGER(version)!=1||!rid||!YAJL_IS_STRING(rid)||!r||!YAJL_IS_STRING(r)||!is_array(txs)){yajl_tree_free(root);fail("root requires v=1, string id/rules, transactions array");return 2;}
    for(size_t i=0;i<YAJL_GET_ARRAY(txs)->len;++i) {
      auto t=YAJL_GET_ARRAY(txs)->values[i]; if(!YAJL_IS_OBJECT(t)){yajl_tree_free(root);fail("transaction must be object");return 2;}
      for(const char *key:{"expected_rule_ids","expected_contains_rule_ids","expected_absent_rule_ids","expected_audit_rule_ids","expected_callback_rule_ids"}) {std::vector<int64_t> parsed;if(field(t,key)&&!ids(field(t,key),parsed)){yajl_tree_free(root);fail(std::string(key)+" must be integer array");return 2;}}
      auto es=field(t,"expected_intervention_status");if(es&&!YAJL_IS_NUMBER(es)){yajl_tree_free(root);fail("expected_intervention_status must be numeric");return 2;}
    }
    std::string id=YAJL_GET_STRING(rid); modsecurity::RulesSet rules;
    int loaded=rules.load(YAJL_GET_STRING(r));
    std::ostringstream result; result<<"{\"id\":"<<quote(id.c_str())<<",\"load\":\""<<(loaded>=0?"accepted":"rejected")<<"\",\"transactions\":[";
    bool case_checked=false, case_failed=false, case_missing=false;
    if(loaded>=0) for(size_t ti=0;ti<YAJL_GET_ARRAY(txs)->len;++ti) {
      auto t=YAJL_GET_ARRAY(txs)->values[ti]; if(!YAJL_IS_OBJECT(t)){yajl_tree_free(root);fail("transaction must be object");return 2;}
      std::string uri,method,client_ip,version; std::vector<std::pair<std::string,std::string>> reqh,resh; std::vector<std::string> body;
      if(!string_field(t,"uri","/",uri)||!string_field(t,"method","GET",method)||!string_field(t,"version","1.1",version)||!string_field(t,"client_ip","127.0.0.1",client_ip)||!pairs(field(t,"request_headers"),reqh)||!pairs(field(t,"response_headers"),resh)||!strings(field(t,"request_body"),body)){yajl_tree_free(root);fail("malformed transaction field");return 2;}
      auto statusv=field(t,"status"); if(statusv&&!YAJL_IS_NUMBER(statusv)){yajl_tree_free(root);fail("status must be numeric");return 2;} int status=statusv?YAJL_GET_INTEGER(statusv):200;
      std::vector<RuleObservation> obs; active_rules=&obs; modsecurity::Transaction tx(&engine,&rules,nullptr);
      result<<(ti?",":"")<<"{\"stages\":[";
      bool first=true; int host_return=0, observed_status=0; bool intervention_seen=false; size_t stage_rule_offset=0;
      auto stage=[&](const char *name,int ret){if(!first)result<<',';first=false;host_return=ret; modsecurity::ModSecurityIntervention it{}; bool hit=tx.intervention(&it); if(hit){intervention_seen=true;observed_status=it.status;}
        const size_t begin=stage_rule_offset; stage_rule_offset=obs.size();
        result<<"{\"phase\":"<<quote(name)<<",\"executed\":true,\"return\":"<<ret<<",\"rule_ids\":[";for(size_t i=begin;i<obs.size();++i){if(i>begin)result<<',';result<<"{\"ordinal\":"<<obs[i].ordinal<<",\"id\":"<<obs[i].id<<"}";} result<<"],\"intervention\":";
        if(hit){result<<"{\"status\":"<<it.status<<",\"pause\":"<<it.pause<<",\"disruptive\":"<<it.disruptive<<",\"url\":"<<quote(it.url)<<",\"log\":"<<quote(it.log)<<"}";modsecurity::intervention::free(&it);}else result<<"null"; result<<'}';};
      stage("connection",tx.processConnection(client_ip.c_str(),12345,"127.0.0.1",80));
      std::string protocol="HTTP/"+version;
      stage("uri",tx.processURI(uri.c_str(),method.c_str(),version.c_str()));
      for(auto &p:reqh)tx.addRequestHeader(p.first.c_str(),p.second.c_str());
      stage("request_headers",tx.processRequestHeaders());
      for(auto &b:body)tx.appendRequestBody(reinterpret_cast<const unsigned char*>(b.data()),b.size());
      stage("request_body",tx.processRequestBody());
      for(auto &p:resh)tx.addResponseHeader(p.first.c_str(),p.second.c_str());
      stage("response_headers",tx.processResponseHeaders(status,protocol.c_str()));
      stage("response_body",tx.processResponseBody()); stage("logging",tx.processLogging());
      // Preserve ModSecurity's structured audit event independently of the
      // existing phase/rule observations. Parse it first so malformed output
      // cannot silently corrupt the enclosing JSONL record.
      std::string audit_json = tx.toJSON(256);
      char audit_err[256]{};
      yajl_val audit = yajl_tree_parse(audit_json.c_str(), audit_err, sizeof audit_err);
      if (!audit || !YAJL_IS_OBJECT(audit)) {
        if (audit) yajl_tree_free(audit);
        yajl_tree_free(root);
        std::cerr << "invalid ModSecurity transaction JSON: " << audit_err << '\n';
        return 2;
      }
      // toJSON() pretty-prints across lines; remove formatting whitespace
      // outside strings so the enclosing output remains JSONL.
      std::string compact;
      bool quoted = false, escaped = false;
      for (char ch : audit_json) {
        if (quoted) {
          compact.push_back(ch);
          if (escaped) escaped = false;
          else if (ch == '\\') escaped = true;
          else if (ch == '"') quoted = false;
        } else if (ch == '"') { quoted = true; compact.push_back(ch); }
        else if (ch != ' ' && ch != '\n' && ch != '\r' && ch != '\t') compact.push_back(ch);
      }
      audit_json.swap(compact);
      modsecurity::ModSecurityIntervention final{}; bool final_hit=tx.intervention(&final); if(final_hit){intervention_seen=true;observed_status=final.status;}
      result<<"],\"omitted_phases\":[],\"host_return\":"<<host_return<<",\"rule_ids\":[";for(size_t i=0;i<obs.size();++i){if(i)result<<',';result<<"{\"ordinal\":"<<obs[i].ordinal<<",\"id\":"<<obs[i].id<<"}";}result<<"],\"intervention\":";
      if(final_hit){result<<"{\"status\":"<<final.status<<",\"pause\":"<<final.pause<<",\"disruptive\":"<<final.disruptive<<",\"url\":"<<quote(final.url)<<",\"log\":"<<quote(final.log)<<"}";modsecurity::intervention::free(&final);} else if(intervention_seen)result<<"{\"status\":"<<observed_status<<"}";else result<<"null";
      bool has=false, good=true; std::vector<int64_t> want;
      auto exact=field(t,"expected_rule_ids"); if(exact){has=true;if(!ids(exact,want)){yajl_tree_free(root);fail("expected_rule_ids must be integer array");return 2;}if(want.size()!=obs.size())good=false;else for(size_t i=0;i<want.size();++i)if(want[i]!=obs[i].id)good=false;}
      for(const char *key:{"expected_contains_rule_ids","expected_absent_rule_ids"}){auto v=field(t,key);if(v){has=true;std::vector<int64_t> expected;if(!ids(v,expected)){yajl_tree_free(root);fail(std::string(key)+" must be integer array");return 2;}for(auto x:expected){bool found=std::any_of(obs.begin(),obs.end(),[&](auto o){return o.id==x;});if((key[9]=='c'&&!found)||(key[9]=='a'&&found))good=false;}}}
      auto audit_ids=audit_rule_ids(audit);
      for(const char *key:{"expected_audit_rule_ids","expected_callback_rule_ids"}) {auto v=field(t,key); if(!v) continue; has=true; std::vector<int64_t> expected; if(!ids(v,expected)){yajl_tree_free(root);fail(std::string(key)+" must be integer array");return 2;} std::vector<int64_t> actual; if(std::strcmp(key,"expected_audit_rule_ids")==0) actual=audit_ids; else for(auto o:obs) actual.push_back(o.id); if(actual!=expected) good=false; }
      auto es=field(t,"expected_intervention_status");if(es){has=true;if(!YAJL_IS_NUMBER(es)){yajl_tree_free(root);fail("expected_intervention_status must be numeric");return 2;}if((intervention_seen?observed_status:0)!=YAJL_GET_INTEGER(es))good=false;}
      result<<",\"expectation\":\""<<(has?(good?"checked-pass":"checked-fail"):"observed-only, no expected field")<<"\",\"audit_rule_ids\":[";
      for(size_t ai=0;ai<audit_ids.size();++ai){if(ai)result<<',';result<<audit_ids[ai];}
      result<<"],\"audit\":"<<audit_json<<"}";
      yajl_tree_free(audit);
      if(!has){++observed_only;case_missing=true;}
      else if(good){++checked;case_checked=true;}
      else{++rejected;case_failed=true;std::cerr<<id<<" tx"<<ti<<" expectation mismatch\n";}
    }
    const char *case_expectation = case_failed ? "checked-fail" :
      (case_checked && !case_missing ? "checked-pass" : "observed-only, no expected field");
    result<<"],\"case_expectation\":"<<quote(case_expectation)<<"}";
    std::cout<<result.str()<<'\n';yajl_tree_free(root);
  }
  std::cerr<<"checked="<<checked<<" observed_only="<<observed_only<<" mismatched="<<rejected<<" total="<<row<<'\n';
  return rejected?1: (checked?0:3);
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <yajl/yajl_tree.h>
#include <yajl/yajl_gen.h>
#include <iostream>
#include <memory>
#include <string>
#include <cstring>
#include <stdexcept>
#include <vector>
#include <thread>
#include <chrono>
#include <unistd.h>

using namespace modsecurity;
struct LogEntry { long long rule_id; int phase; bool disruptive; std::string message; };
static thread_local std::vector<LogEntry> *active_logs = nullptr;
static void log_cb(void *, const void *value) {
    if (active_logs == nullptr || value == nullptr) return;
    auto *message = static_cast<const RuleMessage *>(value);
    active_logs->push_back({message->m_rule.m_ruleId, message->getPhase(),
        message->m_isDisruptive, RuleMessage::log(*message)});
}
static yajl_val get(yajl_val v, const char *key) {
    return yajl_tree_get(v, (const char *[]){key, nullptr}, yajl_t_any);
}
static std::string str(yajl_val v, const char *key, const char *fallback) {
    auto x=get(v,key); return x && YAJL_IS_STRING(x) ? x->u.string : fallback;
}
static long number(yajl_val v,const char *key,long d) {
    auto x=get(v,key); return x && YAJL_IS_INTEGER(x) ? x->u.number.i : d;
}
static std::string bytes(yajl_val v, const std::string &fallback) {
    if (!v) return fallback;
    if (YAJL_IS_STRING(v)) return v->u.string;
    if (YAJL_IS_ARRAY(v)) { std::string out; for (size_t i=0;i<v->u.array.len;i++) { auto b=v->u.array.values[i]; if (!YAJL_IS_INTEGER(b) || b->u.number.i<0 || b->u.number.i>255) throw std::runtime_error("invalid byte array"); out.push_back(static_cast<char>(b->u.number.i)); } return out; }
    throw std::runtime_error("byte value must be a UTF-8 string or byte array");
}
static std::string dump(yajl_gen g) {
    const unsigned char *p=nullptr; size_t n=0; yajl_gen_get_buf(g,&p,&n); return std::string((const char*)p,n);
}
static std::string quote(const std::string &s) { auto g=yajl_gen_alloc(nullptr); yajl_gen_string(g,(const unsigned char*)s.data(),s.size()); auto r=dump(g); yajl_gen_free(g); return r; }
static void emit(yajl_gen g,const char *k,const std::string &s) { yajl_gen_string(g,(const unsigned char*)k,strlen(k)); yajl_gen_string(g,(const unsigned char*)s.data(),s.size()); }
// intervention() transfers ownership of its string fields to the caller.
// Capture the complete public result before freeing it; the phase callback
// is the only point at which a disruptive intervention is still available.
static std::string intervention_json(const ModSecurityIntervention &i) {
    auto g=yajl_gen_alloc(nullptr); yajl_gen_map_open(g);
    yajl_gen_string(g,(const unsigned char*)"status",6); yajl_gen_integer(g,i.status);
    yajl_gen_string(g,(const unsigned char*)"disruptive",10); yajl_gen_bool(g,i.disruptive);
    if(i.url) { yajl_gen_string(g,(const unsigned char*)"url",3); yajl_gen_string(g,(const unsigned char*)i.url,strlen(i.url)); }
    if(i.log) { yajl_gen_string(g,(const unsigned char*)"log",3); yajl_gen_string(g,(const unsigned char*)i.log,strlen(i.log)); }
    yajl_gen_map_close(g); auto result=dump(g); yajl_gen_free(g); return result;
}
static std::string process(yajl_val c) {
    std::string out; auto g=yajl_gen_alloc(nullptr); yajl_gen_map_open(g);
    auto rules=get(c,"rules"); std::string ruleText;
    if (rules && YAJL_IS_STRING(rules)) ruleText=rules->u.string;
    else if (rules && YAJL_IS_ARRAY(rules)) { for(size_t i=0;i<rules->u.array.len;i++){auto b=rules->u.array.values[i]; if(!YAJL_IS_INTEGER(b)||b->u.number.i<0||b->u.number.i>255) throw std::runtime_error("invalid rules byte array"); ruleText.push_back((char)b->u.number.i);} }
    else throw std::runtime_error("rules must be string or byte array");
    if (ruleText.find('\0') != std::string::npos) throw std::runtime_error("NUL in rule input is unsupported by public API");
    auto probes=get(c,"probes");
    if (probes && !YAJL_IS_ARRAY(probes))
        throw std::runtime_error("probes must be an array");
    std::vector<LogEntry> logs;
    active_logs = &logs;
    ModSecurity ms; ms.setConnectorInformation("Slate/1");
    ms.setServerLogCb(log_cb, RuleMessageLogProperty);
    if (ms.whoAmI().find("ModSecurity v3.0.17 ") != 0)
        throw std::runtime_error("runtime library is not ModSecurity v3.0.17: " + ms.whoAmI());
    RulesSet rs; int loaded=rs.load(ruleText.c_str());
    const bool accepted = loaded >= 0;
    yajl_gen_string(g,(const unsigned char*)"load",4); yajl_gen_string(g,(const unsigned char*)(accepted?"accept":"reject"),6);
    emit(g,"reason",accepted?"":rs.getParserError());
    bool audit_enabled=false;
    { std::istringstream lines(ruleText); std::string line; while(std::getline(lines,line)) {
      std::istringstream words(line); std::string directive,mode; words>>directive>>mode;
      std::transform(directive.begin(),directive.end(),directive.begin(),[](unsigned char ch){return std::tolower(ch);});
      std::transform(mode.begin(),mode.end(),mode.begin(),[](unsigned char ch){return std::tolower(ch);});
      if(directive=="secauditengine"&&(mode=="on"||mode=="relevantonly")) audit_enabled=true;
    }}
    out = "{\"load\":" + quote(accepted?"accept":"reject") + ",\"reason\":" + quote(accepted?"":rs.getParserError()) + ",\"phase_schema\":2,\"audit_enabled\":" + (audit_enabled?"true":"false") + ",\"transactions\":[";
    auto txs=get(c,"transactions");
    if(txs && YAJL_IS_ARRAY(txs)) for(size_t i=0;i<txs->u.array.len;i++) {
        auto t=txs->u.array.values[i]; auto txg=yajl_gen_alloc(nullptr); yajl_gen_map_open(txg);
        if (!YAJL_IS_OBJECT(t)) throw std::runtime_error("transaction must be an object");
        auto wait=number(t,"wait_ms",0); if(wait<0) throw std::runtime_error("wait_ms must be nonnegative");
        std::this_thread::sleep_for(std::chrono::milliseconds(wait));
      if(accepted) {
        const std::string transaction_id = "slate-tx-" + std::to_string(i);
        Transaction tx(&ms,&rs,transaction_id.c_str(),nullptr);
        std::vector<std::string> probe_snapshots;
        auto snapshot = [&](const char *phase) {
          std::vector<std::string> values;
          for(size_t p=0; probes && YAJL_IS_ARRAY(probes) && p<probes->u.array.len; ++p) {
            auto name=probes->u.array.values[p];
            if(!YAJL_IS_STRING(name)) throw std::runtime_error("probe names must be strings");
            std::string full=name->u.string, key=full;
            if(key.rfind("TX:",0)==0 || key.rfind("TX.",0)==0) key.erase(0,3);
            auto value=tx.m_collections.m_tx_collection
              ? tx.m_collections.m_tx_collection->resolveFirst(key) : nullptr;
            values.push_back(std::string("{\"name\":")+quote(full)+",\"available\":"+
              (value?"true":"false")+(value?",\"value\":"+quote(*value):"")+"}");
          }
          std::string snapshot_json = std::string("{\"phase\":") + quote(phase) + ",\"values\":[";
          for (size_t n = 0; n < values.size(); ++n) {
            if (n) snapshot_json += ",";
            snapshot_json += values[n];
          }
          snapshot_json += "]}";
          probe_snapshots.push_back(std::move(snapshot_json));
        };
        std::vector<int> returns;
        std::vector<std::string> phase_ids;
        std::string captured_intervention;
        auto completed = [&](const char *phase, int result) {
          returns.push_back(result); phase_ids.emplace_back(phase); snapshot(phase);
          ModSecurityIntervention pending{};
          const bool interrupted=tx.intervention(&pending);
          if (interrupted) { captured_intervention=intervention_json(pending); modsecurity::intervention::free(&pending); }
          return interrupted;
        };
        int conn=tx.processConnection(str(t,"client_ip","127.0.0.1").c_str(),number(t,"client_port",12345),str(t,"server_ip","127.0.0.1").c_str(),number(t,"server_port",80));
        bool stopped=completed("Connection",conn);
        auto uriText=bytes(get(t,"uri"),"/"); auto method=bytes(get(t,"method"),"GET"); auto version=bytes(get(t,"version"),"1.1");
        if(uriText.find('\0')!=std::string::npos||method.find('\0')!=std::string::npos||version.find('\0')!=std::string::npos) throw std::runtime_error("NUL in URI/method/version unsupported by public API");
        int uri=0,rh=0,rb=0,sh=0,sb=0,lg=0;
        if(!stopped){uri=tx.processURI(uriText.c_str(),method.c_str(),version.c_str());stopped=completed("Uri",uri);}
        auto add_headers=[&](const char *key, bool request){auto headers=get(t,key); if(!headers)return; if(!YAJL_IS_ARRAY(headers)) throw std::runtime_error("headers must be arrays"); for(size_t h=0;h<headers->u.array.len;h++){auto pair=headers->u.array.values[h];if(!YAJL_IS_ARRAY(pair)||pair->u.array.len!=2) throw std::runtime_error("header must be [name,value]"); auto k=bytes(pair->u.array.values[0],""); auto v=bytes(pair->u.array.values[1],""); if(request)tx.addRequestHeader(k,v);else tx.addResponseHeader(k,v);}};
        auto body=get(t,"request_body");
        if(!stopped){add_headers("request_headers",true);rh=tx.processRequestHeaders();stopped=completed("RequestHeaders",rh);}
        if(!stopped){if(body){if(!YAJL_IS_ARRAY(body))throw std::runtime_error("request_body must be chunks array");for(size_t b=0;b<body->u.array.len;b++){auto chunk=body->u.array.values[b];auto s=bytes(chunk,"");tx.appendRequestBody((const unsigned char*)s.data(),s.size());}}rb=tx.processRequestBody();stopped=completed("RequestBody",rb);}
        auto protocol=bytes(get(t,"protocol"),"HTTP/1.1");
        if(!stopped){add_headers("response_headers",false);sh=tx.processResponseHeaders(number(t,"status",200),protocol);stopped=completed("ResponseHeaders",sh);}
        auto response=get(t,"response_body");
        if(!stopped){if(response){if(!YAJL_IS_ARRAY(response))throw std::runtime_error("response_body must be chunks array");for(size_t b=0;b<response->u.array.len;b++){auto chunk=response->u.array.values[b];auto s=bytes(chunk,"");tx.appendResponseBody((const unsigned char*)s.data(),s.size());}}sb=tx.processResponseBody();stopped=completed("ResponseBody",sb);}
        if(!stopped){lg=tx.processLogging();completed("Logging",lg);}
        emit(txg,"transaction_id",transaction_id);
        yajl_gen_string(txg,(const unsigned char*)"returns",7); yajl_gen_array_open(txg); for(int v:returns) yajl_gen_integer(txg,v); yajl_gen_array_close(txg);
        // Keep the phase association explicit: sparse/legacy return arrays
        // must never be aligned to guessed phase indices.
        yajl_gen_string(txg,(const unsigned char*)"phase_ids",9); yajl_gen_array_open(txg);
        for (const auto &phase : phase_ids) yajl_gen_string(txg,(const unsigned char*)phase.data(),phase.size());
        yajl_gen_array_close(txg);
        // The public C++ API exposes the TX collection and its public
        // resolveFirst method. Probe names are metadata, never rule input.
        // Emit one snapshot at each completed phase boundary so ordered TX
        // mutations are observable without injecting rules.
        yajl_gen_string(txg,(const unsigned char*)"probes",6); yajl_gen_array_open(txg);
        for (const auto &snapshot_json : probe_snapshots) {
          yajl_val parsed=yajl_tree_parse(snapshot_json.c_str(),nullptr,0);
          if (!parsed) throw std::runtime_error("internal probe snapshot JSON error");
          yajl_gen_map_open(txg);
          yajl_gen_string(txg,(const unsigned char*)"phase",5);
          auto phase_value=get(parsed,"phase");
          yajl_gen_string(txg,(const unsigned char*)phase_value->u.string,strlen(phase_value->u.string));
          yajl_gen_string(txg,(const unsigned char*)"values",6); yajl_gen_array_open(txg);
          auto vals=get(parsed,"values");
          for(size_t n=0;n<vals->u.array.len;n++) {
            auto v=vals->u.array.values[n]; yajl_gen_map_open(txg);
            auto name=get(v,"name"); yajl_gen_string(txg,(const unsigned char*)"name",4); yajl_gen_string(txg,(const unsigned char*)name->u.string,strlen(name->u.string));
            auto available=get(v,"available"); yajl_gen_string(txg,(const unsigned char*)"available",9); yajl_gen_bool(txg,YAJL_IS_TRUE(available));
            auto value=get(v,"value"); if(value){yajl_gen_string(txg,(const unsigned char*)"value",5);yajl_gen_string(txg,(const unsigned char*)value->u.string,strlen(value->u.string));}
            yajl_gen_map_close(txg);
          }
          yajl_gen_array_close(txg); yajl_gen_map_close(txg); yajl_tree_free(parsed);
        }
        yajl_gen_array_close(txg);
        yajl_gen_string(txg,(const unsigned char*)"logs",4); yajl_gen_array_open(txg);
        for(const auto &entry: logs) { yajl_gen_map_open(txg); yajl_gen_string(txg,(const unsigned char*)"rule_id",7); yajl_gen_integer(txg,static_cast<long long>(entry.rule_id)); yajl_gen_string(txg,(const unsigned char*)"phase",5); yajl_gen_integer(txg,entry.phase); yajl_gen_string(txg,(const unsigned char*)"disruptive",10); yajl_gen_bool(txg,entry.disruptive); emit(txg,"message",entry.message); yajl_gen_map_close(txg); }
        yajl_gen_array_close(txg); logs.clear();
        // Serialize the requested audit parts through the public audit-log API.
        // v3.0.17 applies transaction-local ctl:auditLogParts modifiers after
        // the ruleset mask, in encounter order.
        int audit_parts = rs.m_auditLog ? rs.m_auditLog->getParts() : 0;
        for (const auto &modifier : tx.m_auditLogModifier) {
          audit_parts = modifier.first == 0
              ? audit_log::AuditLog::addParts(audit_parts, modifier.second)
              : audit_log::AuditLog::removeParts(audit_parts, modifier.second);
        }
        emit(txg,"audit",tx.toJSON(audit_parts));
        yajl_gen_string(txg,(const unsigned char*)"http_response",13); yajl_gen_map_open(txg);
        yajl_gen_string(txg,(const unsigned char*)"status",6); yajl_gen_map_open(txg);
        yajl_gen_string(txg,(const unsigned char*)"available",9); yajl_gen_bool(txg,true);
        // Host response input is always available: absent status resolves to
        // the protocol default 200. This is distinct from delivered phases,
        // audit response code, and intervention status.
        yajl_gen_string(txg,(const unsigned char*)"value",5); yajl_gen_integer(txg,number(t,"status",200));
        yajl_gen_map_close(txg); yajl_gen_map_close(txg);
        yajl_gen_string(txg,(const unsigned char*)"intervention",12);
        if(!captured_intervention.empty()){ yajl_val saved=yajl_tree_parse(captured_intervention.c_str(),nullptr,0); if(!saved) throw std::runtime_error("internal intervention JSON error"); yajl_gen_map_open(txg); auto status=get(saved,"status"); auto disruptive=get(saved,"disruptive"); yajl_gen_string(txg,(const unsigned char*)"status",6); yajl_gen_integer(txg,status->u.number.i); yajl_gen_string(txg,(const unsigned char*)"disruptive",10); yajl_gen_bool(txg,YAJL_IS_TRUE(disruptive)); auto url=get(saved,"url"); if(url){yajl_gen_string(txg,(const unsigned char*)"url",3);yajl_gen_string(txg,(const unsigned char*)url->u.string,strlen(url->u.string));} auto log=get(saved,"log"); if(log){yajl_gen_string(txg,(const unsigned char*)"log",3);yajl_gen_string(txg,(const unsigned char*)log->u.string,strlen(log->u.string));} yajl_gen_map_close(txg); yajl_tree_free(saved); }
        else yajl_gen_null(txg);
      } else { emit(txg,"transaction_id","slate-tx-"+std::to_string(i)); emit(txg,"error","SLATE_UNEXECUTED_AFTER_REJECTION"); }
      yajl_gen_map_close(txg); if(i) out+=","; out+=dump(txg); yajl_gen_clear(txg); yajl_gen_free(txg);
    }
    active_logs = nullptr;
    out+="]}"; yajl_gen_clear(g); yajl_gen_free(g); return out;
}
int main(){
 if(std::string(MODSECURITY_VERSION)!="3.0.17"){std::cerr<<"wrong ModSecurity headers\n";return 2;}
 std::string line; while(std::getline(std::cin,line)){
   std::string result;
   // ModSecurity may emit connector/debug chatter directly to fd 1 while
   // processing rules. Keep the JSONL protocol strict: temporarily route all
   // library stdout to stderr, then write the one adapter record after restore.
   std::fflush(stdout); std::cout.flush();
   const int saved_stdout=dup(STDOUT_FILENO);
   if(saved_stdout<0 || dup2(STDERR_FILENO,STDOUT_FILENO)<0) return 3;
   auto tree=yajl_tree_parse(line.c_str(),nullptr,0);
   if(!tree) result="{\"error\":\"invalid JSON\"}";
   else { try{ auto id=get(tree,"dispatch_id"); auto c=get(tree,"case"); if(!id||!YAJL_IS_STRING(id)||!c) throw std::runtime_error("invalid dispatch envelope"); result=process(c); result.insert(1,"\"dispatch_id\":"+quote(id->u.string)+","); }catch(const std::exception&e){result="{\"error\":"+quote(e.what())+"}";} yajl_tree_free(tree); }
   std::fflush(stdout); std::cout.flush();
   if(dup2(saved_stdout,STDOUT_FILENO)<0) return 3;
   close(saved_stdout);
   std::cout<<result<<"\n"; std::cout.flush();
 }
}

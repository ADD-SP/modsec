#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <yajl/yajl_tree.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <string>
#include <thread>
#include <chrono>
#include <vector>
#include <algorithm>

static yajl_val get(yajl_val v, const char *k) {
    const char *p[] = {k, nullptr}; return yajl_tree_get(v, p, yajl_t_any);
}
static void allowed_keys(yajl_val v, const std::vector<std::string>& allowed, const std::string& path) {
    if (!v || !YAJL_IS_OBJECT(v)) throw std::runtime_error("invalid field at " + path);
    auto *obj=YAJL_GET_OBJECT(v);
    for (size_t i=0;i<obj->len;i++) if (std::find(allowed.begin(),allowed.end(),obj->keys[i])==allowed.end())
        throw std::runtime_error("unknown key at " + path + "." + obj->keys[i]);
}
static std::string str(yajl_val v, const char *fallback) {
    if (!v || YAJL_IS_NULL(v)) return fallback;
    if (YAJL_IS_STRING(v)) return std::string(YAJL_GET_STRING(v));
    if (YAJL_IS_ARRAY(v)) {
        std::string s;
        for (size_t i=0;i<YAJL_GET_ARRAY(v)->len;i++) {
            yajl_val b=YAJL_GET_ARRAY(v)->values[i];
            if (!YAJL_IS_NUMBER(b)) throw std::runtime_error("byte array contains non-number");
            long n=YAJL_GET_INTEGER(b); if(n<0||n>255) throw std::runtime_error("byte out of range");
            s.push_back(static_cast<char>(n));
        } return s;
    }
    throw std::runtime_error("expected byte string or byte array");
}
static long number(yajl_val v, long d) { if(!v) return d; if(!YAJL_IS_NUMBER(v)) throw std::runtime_error("expected nonnegative integer"); long n=YAJL_GET_INTEGER(v); if(n<0) throw std::runtime_error("negative integer"); return n; }
static void validate_bytes(yajl_val v,const std::string& path) {
    if(!v) return;
    if(YAJL_IS_STRING(v)) return;
    if(!YAJL_IS_ARRAY(v)) throw std::runtime_error("invalid byte field at "+path);
    auto *a=YAJL_GET_ARRAY(v);
    for(size_t j=0;j<a->len;j++) { auto *x=a->values[j]; if(!YAJL_IS_INTEGER(x)||YAJL_GET_INTEGER(x)<0||YAJL_GET_INTEGER(x)>255) throw std::runtime_error("invalid byte at "+path+"["+std::to_string(j)+"]"); }
}
static void validate_case(yajl_val root) {
    allowed_keys(root,{"v","id","rules","transactions","probes"},"case");
    yajl_val v=get(root,"v"); if(!v||!YAJL_IS_INTEGER(v)||YAJL_GET_INTEGER(v)!=1) throw std::runtime_error("invalid field at v");
    yajl_val id=get(root,"id"); if(id&&!YAJL_IS_STRING(id)) throw std::runtime_error("invalid field at id");
    validate_bytes(get(root,"rules"),"rules"); if(!get(root,"rules")) throw std::runtime_error("rules required");
    yajl_val p=get(root,"probes"); if(p) { if(!YAJL_IS_ARRAY(p)) throw std::runtime_error("invalid field at probes"); for(size_t i=0;i<YAJL_GET_ARRAY(p)->len;i++) if(!YAJL_IS_STRING(YAJL_GET_ARRAY(p)->values[i])) throw std::runtime_error("invalid field at probes["+std::to_string(i)+"]"); }
    yajl_val ts=get(root,"transactions"); if(!ts||!YAJL_IS_ARRAY(ts)) throw std::runtime_error("transactions must be an array");
    const std::vector<std::string> keys={"client_ip","client_port","server_ip","server_port","method","uri","version","request_headers","request_body","status","protocol","response_headers","response_body","wait_ms"};
    for(size_t i=0;i<YAJL_GET_ARRAY(ts)->len;i++) {
        yajl_val t=YAJL_GET_ARRAY(ts)->values[i]; std::string path="transactions["+std::to_string(i)+"]"; allowed_keys(t,keys,path);
        for(const char*k:{"client_ip","server_ip","method","uri","version","protocol"}) validate_bytes(get(t,k),path+"."+k);
        for(const char*k:{"client_port","server_port","status","wait_ms"}) { yajl_val n=get(t,k); if(n) { if(!YAJL_IS_INTEGER(n)||YAJL_GET_INTEGER(n)<0||((std::string(k)!="wait_ms")&&YAJL_GET_INTEGER(n)>65535)) throw std::runtime_error("invalid integer at "+path+"."+k); } }
        for(const char*k:{"request_body","response_body"}) { yajl_val b=get(t,k); if(b) { if(!YAJL_IS_ARRAY(b)) throw std::runtime_error("invalid body at "+path+"."+k); for(size_t j=0;j<YAJL_GET_ARRAY(b)->len;j++) validate_bytes(YAJL_GET_ARRAY(b)->values[j],path+"."+k+"["+std::to_string(j)+"]"); } }
        for(const char*k:{"request_headers","response_headers"}) { yajl_val h=get(t,k); if(h) { if(!YAJL_IS_ARRAY(h)) throw std::runtime_error("invalid headers at "+path+"."+k); for(size_t j=0;j<YAJL_GET_ARRAY(h)->len;j++) { std::string hp=path+"."+k+"["+std::to_string(j)+"]"; yajl_val pair=YAJL_GET_ARRAY(h)->values[j]; if(!YAJL_IS_ARRAY(pair)||YAJL_GET_ARRAY(pair)->len!=2) throw std::runtime_error("invalid header pair at "+hp); for(size_t n=0;n<2;n++) validate_bytes(YAJL_GET_ARRAY(pair)->values[n],hp+"["+std::to_string(n)+"]"); } } }
    }
}
static std::string quote(const std::string &s) {
    // JSON strings must be UTF-8. Preserve arbitrary engine bytes as a
    // disjoint tagged value rather than emitting malformed JSON or lossy text.
    bool valid = true;
    for (size_t i = 0; i < s.size();) {
        unsigned char c = static_cast<unsigned char>(s[i]);
        if (c < 0x80) { ++i; continue; }
        size_t n = c >= 0xc2 && c <= 0xdf ? 2 : c >= 0xe0 && c <= 0xef ? 3 : c >= 0xf0 && c <= 0xf4 ? 4 : 0;
        if (!n || i + n > s.size()) { valid = false; break; }
        for (size_t j=1;j<n;j++) if ((static_cast<unsigned char>(s[i+j]) & 0xc0) != 0x80) valid=false;
        if (!valid) break;
        unsigned char b=static_cast<unsigned char>(s[i+1]);
        if ((c==0xe0 && b<0xa0)||(c==0xed && b>=0xa0)||(c==0xf0 && b<0x90)||(c==0xf4 && b>=0x90)) { valid=false; break; }
        i+=n;
    }
    if (!valid) {
        const char *hex="0123456789abcdef";
        std::ostringstream encoded; encoded << "{\"byte_hex\":\"";
        for (unsigned char c : s) encoded << hex[c>>4] << hex[c&15];
        encoded << "\"}"; return encoded.str();
    }
    std::ostringstream o; o << '"';
    for(unsigned char c:s) {
        if(c=='"') o << "\\\"";
        else if(c=='\\') o << "\\\\";
        else if(c=='\n') o << "\\n";
        else if(c=='\r') o << "\\r";
        else if(c=='\t') o << "\\t";
        else if(c<32) { const char *h="0123456789abcdef"; o<<"\\u00"<<h[c>>4]<<h[c&15]; }
        else o << static_cast<char>(c);
    }
    o << '"'; return o.str();
}
static std::string quote_key(const std::string &s) {
    const char *hex="0123456789abcdef"; std::ostringstream o; o << '"';
    for (unsigned char c : s) {
        if (c >= 0x80) o << "\\u00" << hex[c>>4] << hex[c&15];
        else if(c=='"') o<<"\\\""; else if(c=='\\') o<<"\\\\";
        else if(c=='\n') o<<"\\n"; else if(c=='\r') o<<"\\r"; else if(c=='\t') o<<"\\t";
        else if(c<32) o<<"\\u00"<<hex[c>>4]<<hex[c&15]; else o<<static_cast<char>(c);
    }
    o << '"'; return o.str();
}
struct Outcome { std::vector<std::string> logs; };
static void log_cb(void *data, const void *msg) { auto *o=static_cast<Outcome*>(data); if(msg) o->logs.emplace_back(static_cast<const char*>(msg)); }


static std::string run(yajl_val root) {
    validate_case(root);
    allowed_keys(root,{"v","id","rules","transactions","probes"},"case");
    yajl_val vv=get(root,"v"); if(!vv || !YAJL_IS_NUMBER(vv) || YAJL_GET_INTEGER(vv)!=1) throw std::runtime_error("invalid field at v");
    yajl_val id=get(root,"id"); if(id && !YAJL_IS_STRING(id)) throw std::runtime_error("invalid field at id");
    yajl_val rv=get(root,"rules"); if(!rv) throw std::runtime_error("rules required");
    std::string rules=str(rv,"");
    std::vector<std::string> probes;
    yajl_val pv=get(root,"probes");
    if (pv) { if(!YAJL_IS_ARRAY(pv)) throw std::runtime_error("invalid field at probes"); for(size_t j=0;j<YAJL_GET_ARRAY(pv)->len;j++) {
        yajl_val p=YAJL_GET_ARRAY(pv)->values[j];
        if(!YAJL_IS_STRING(p)) throw std::runtime_error("probe must be string");
        probes.emplace_back(YAJL_GET_STRING(p));
    }}
    auto *ms=new modsecurity::ModSecurity(); ms->setConnectorInformation("opal-reference-v1"); ms->setServerLogCb(log_cb, modsecurity::TextLogProperty);
    auto *rs=new modsecurity::RulesSet(); int loaded=rs->load(rules.c_str());
    std::ostringstream out; out << "{\"engine\":\"libmodsecurity\",\"version\":" << quote(ms->whoAmI()) << ",\"accepted\":" << (loaded>=0?"true":"false") << ",\"load_result\":"<<loaded<<",\"rejection_reason\":"<<quote(loaded<0?rs->m_parserError.str():"")<<",\"transactions\":[";
    yajl_val txs=get(root,"transactions"); if(!YAJL_IS_ARRAY(txs)) throw std::runtime_error("transactions must be an array");
    static const std::vector<std::string> txkeys={"client_ip","client_port","server_ip","server_port","method","uri","version","request_headers","request_body","status","protocol","response_headers","response_body","wait_ms"};
    for(size_t i=0;i<YAJL_GET_ARRAY(txs)->len;i++) allowed_keys(YAJL_GET_ARRAY(txs)->values[i],txkeys,"transactions["+std::to_string(i)+"]");
    if(loaded>=0) for(size_t i=0;i<YAJL_GET_ARRAY(txs)->len;i++) {
        yajl_val tx=YAJL_GET_ARRAY(txs)->values[i]; Outcome obs;
        const long wait_ms = number(get(tx,"wait_ms"),0);
        if (wait_ms > 0) std::this_thread::sleep_for(std::chrono::milliseconds(wait_ms));
        modsecurity::Transaction t(ms,rs,&obs);
        auto field=[&](const char*k,const char*d){return str(get(tx,k),d);};
        long cp=number(get(tx,"client_port"),12345), sp=number(get(tx,"server_port"),80);
        auto sample=[&](){ std::ostringstream s; s << '{'; bool first=true; for(const auto &p:probes) { if(!first)s<<','; first=false; s<<quote_key(p)<<": ["; std::vector<const modsecurity::VariableValue*> values; t.m_collections.m_tx_collection->resolveSingleMatch(p.substr(3), &values); for(size_t k=0;k<values.size();k++){if(k)s<<',';s<<quote(values[k]->getValue());} s<<']'; } s << '}'; return s.str(); };
        std::vector<std::string> observations;
        std::vector<int> probe_phase_ids;
        auto record_probe=[&](int phase){ observations.push_back(sample()); probe_phase_ids.push_back(phase); };
        int conn=t.processConnection(field("client_ip","127.0.0.1").c_str(),(int)cp,field("server_ip","127.0.0.1").c_str(),(int)sp);
        record_probe(1);
        std::vector<int> phase_ids{1};
        // intervention() consumes the transaction's pending intervention. Keep
        // the first complete result: subsequent polling would erase it.
        modsecurity::ModSecurityIntervention it{};
        bool has_intervention=false;
        auto capture_intervention=[&](){
            if (!has_intervention) has_intervention=t.intervention(&it);
            return has_intervention;
        };
        int uri=0, headers=0, rb=0, rh=0, rbb=0;
        std::vector<int> returns{conn};
        if(!capture_intervention()) { uri=t.processURI(field("uri","/").c_str(),field("method","GET").c_str(),field("version","1.1").c_str()); phase_ids.push_back(2); returns.push_back(uri); capture_intervention(); }
        if (phase_ids.size() >= 2 && phase_ids.back() == 2) record_probe(2);
        yajl_val hs=get(tx,"request_headers");
        if(!capture_intervention()) {
            if(hs && YAJL_IS_ARRAY(hs)) for(size_t j=0;j<YAJL_GET_ARRAY(hs)->len;j++){auto p=YAJL_GET_ARRAY(hs)->values[j]; if(!YAJL_IS_ARRAY(p)||YAJL_GET_ARRAY(p)->len!=2) throw std::runtime_error("header must be pair"); auto a=YAJL_GET_ARRAY(p); t.addRequestHeader(str(a->values[0],"").c_str(),str(a->values[1],"").c_str());}
            headers=t.processRequestHeaders(); phase_ids.push_back(3); returns.push_back(headers); capture_intervention();
        }
        if (phase_ids.size() >= 2 && phase_ids.back() == 3) record_probe(3);
        yajl_val body=get(tx,"request_body"); if(!capture_intervention()) {
            if(body&&YAJL_IS_ARRAY(body)) for(size_t j=0;j<YAJL_GET_ARRAY(body)->len;j++){std::string b=str(YAJL_GET_ARRAY(body)->values[j],""); t.appendRequestBody(reinterpret_cast<const unsigned char*>(b.data()),b.size());}
            rb=t.processRequestBody(); phase_ids.push_back(4); returns.push_back(rb); capture_intervention();
        }
        if (phase_ids.size() >= 2 && phase_ids.back() == 4) record_probe(4);
        yajl_val rhs=get(tx,"response_headers");
        if(!capture_intervention()) {
            if(rhs && YAJL_IS_ARRAY(rhs)) for(size_t j=0;j<YAJL_GET_ARRAY(rhs)->len;j++){auto p=YAJL_GET_ARRAY(rhs)->values[j]; if(!YAJL_IS_ARRAY(p)||YAJL_GET_ARRAY(p)->len!=2) throw std::runtime_error("header must be pair"); auto a=YAJL_GET_ARRAY(p); t.addResponseHeader(str(a->values[0],"").c_str(),str(a->values[1],"").c_str());}
            rh=t.processResponseHeaders((int)number(get(tx,"status"),200),field("protocol","HTTP/1.1")); phase_ids.push_back(5); returns.push_back(rh); capture_intervention();
        }
        if (phase_ids.size() >= 2 && phase_ids.back() == 5) record_probe(5);
        yajl_val rbody=get(tx,"response_body"); if(!capture_intervention()) {
            if(rbody&&YAJL_IS_ARRAY(rbody)) for(size_t j=0;j<YAJL_GET_ARRAY(rbody)->len;j++){std::string b=str(YAJL_GET_ARRAY(rbody)->values[j],""); t.appendResponseBody(reinterpret_cast<const unsigned char*>(b.data()),b.size());}
            rbb=t.processResponseBody(); phase_ids.push_back(6); returns.push_back(rbb); capture_intervention();
        }
        if (phase_ids.size() >= 2 && phase_ids.back() == 6) record_probe(6);
        int log=t.processLogging(); phase_ids.push_back(7); returns.push_back(log); capture_intervention();
        if(i) out << ',';
        out<<"{\"index\":"<<i<<",\"returns\":["; for(size_t p=0;p<returns.size();p++){if(p)out<<',';out<<returns[p];} out<<"],\"phase_ids\":["; for(size_t p=0;p<phase_ids.size();p++){if(p)out<<',';out<<phase_ids[p];} out<<"],\"intervention\":";
        if(has_intervention) out<<"{\"status\":"<<it.status<<",\"disruptive\":"<<(it.disruptive?"true":"false")<<",\"url\":"<<quote(it.url?it.url:"")<<",\"log\":"<<quote(it.log?it.log:"")<<"}";
        else out<<"null";
        out<<",\"logs\":["; for(size_t j=0;j<obs.logs.size();j++){if(j)out<<',';out<<quote(obs.logs[j]);} out<<"],\"audit_logs\":[";
        bool first_audit=true;
        for (const auto &message : t.m_rulesMessages) {
            if (!first_audit) out << ',';
            first_audit=false;
            const auto &rule=static_cast<const modsecurity::RuleWithActions&>(message.m_rule);
            out << "{\"rule_id\":" << rule.m_ruleId << ",\"log_message\":" << quote(message.log())
                << ",\"phase\":" << message.getPhase() << ",\"severity\":" << message.m_severity
                << ",\"disruptive\":" << (message.m_isDisruptive?"true":"false") << '}';
        }
        out<<"],\"audit_raw\":"<<quote(t.toJSON(-1))<<",\"probe_phase_ids\":["; for(size_t j=0;j<probe_phase_ids.size();j++){if(j)out<<',';out<<probe_phase_ids[j];} out<<"],\"probes\":["; for(size_t j=0;j<observations.size();j++){if(j)out<<',';out<<observations[j];} out<<"]}";
        modsecurity::intervention::free(&it);
    }
    out<<"]}"; delete rs; delete ms; return out.str();
}
int main(int argc, char **argv) {
    if (argc == 2 && std::strcmp(argv[1], "--quote-self-test") == 0) {
        const std::string valid("ok\xc3\xa9", 4);
        const std::string invalid("\xff\0\xc0\xaf", 4);
        const std::string valid_json = quote(valid);
        const std::string invalid_json = quote(invalid);
        if (valid_json != "\"ok\xc3\xa9\"") return 2;
        if (invalid_json != "{\"byte_hex\":\"ff00c0af\"}") return 3;
        // Parse both serialized forms to exercise actual JSON validity and the
        // lossless invalid-byte representation, not merely string formatting.
        yajl_val valid_value = yajl_tree_parse(valid_json.c_str(), nullptr, 0);
        if (!valid_value || !YAJL_IS_STRING(valid_value) ||
            std::string(YAJL_GET_STRING(valid_value)) != valid) {
            if (valid_value) yajl_tree_free(valid_value);
            return 4;
        }
        yajl_tree_free(valid_value);
        yajl_val invalid_value = yajl_tree_parse(invalid_json.c_str(), nullptr, 0);
        yajl_val encoded = get(invalid_value, "byte_hex");
        if (!invalid_value || !YAJL_IS_OBJECT(invalid_value) || !encoded ||
            !YAJL_IS_STRING(encoded) || std::string(YAJL_GET_STRING(encoded)) != "ff00c0af") {
            if (invalid_value) yajl_tree_free(invalid_value);
            return 5;
        }
        yajl_tree_free(invalid_value);
        if (quote_key(std::string("k\xff", 2)) != "\"k\\u00ff\"") return 6;
        return 0;
    }
    std::string line;
    while(std::getline(std::cin,line)) {
        yajl_val root=yajl_tree_parse(line.c_str(),nullptr,0);
        try { if(!root) throw std::runtime_error("invalid JSON"); std::cout<<run(root)<<'\n'; }
        catch(const std::exception&e) { std::cout<<"{\"status\":\"invalid_input\",\"error\":"<<quote(e.what())<<"}\n"; }
        if(root) yajl_tree_free(root);
        std::cout.flush();
    }
}

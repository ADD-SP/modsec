#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <modsecurity/anchored_variable.h>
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

static yajl_val get(yajl_val v, const char *k) {
    const char *p[] = {k, nullptr}; return yajl_tree_get(v, p, yajl_t_any);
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
static std::string quote(const std::string &s) {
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
struct Outcome { std::vector<std::string> logs; };
static void log_cb(void *data, const void *msg) { auto *o=static_cast<Outcome*>(data); if(msg) o->logs.emplace_back(static_cast<const char*>(msg)); }

static modsecurity::AnchoredVariable *tx_variable(modsecurity::Transaction &t,
    const std::string &key) {
    // This deliberately exposes only the scalar transaction-anchored TX namespace.
    // Unsupported names are rejected by the Rust driver before either adapter runs.
#define TX_FIELD(name) if (key == #name) return &t.m_variable##name
    TX_FIELD(RequestURI); TX_FIELD(RequestURIRaw); TX_FIELD(RequestMethod);
    TX_FIELD(RequestProtocol); TX_FIELD(RequestFilename); TX_FIELD(RequestBasename);
    TX_FIELD(RequestLine); TX_FIELD(QueryString); TX_FIELD(PathInfo);
    TX_FIELD(ResponseStatus); TX_FIELD(ResponseProtocol); TX_FIELD(ResponseBody);
    TX_FIELD(RemoteAddr); TX_FIELD(RemoteHost); TX_FIELD(RemotePort);
    TX_FIELD(ServerAddr); TX_FIELD(ServerName); TX_FIELD(ServerPort);
    TX_FIELD(RequestBody); TX_FIELD(RequestBodyLength); TX_FIELD(UniqueID);
    TX_FIELD(SessionID); TX_FIELD(UserID); TX_FIELD(AuthType);
#undef TX_FIELD
    return nullptr;
}

static std::string run(yajl_val root) {
    yajl_val rv=get(root,"rules"); if(!rv) throw std::runtime_error("rules required");
    std::string rules=str(rv,"");
    std::vector<std::string> probes;
    yajl_val pv=get(root,"probes");
    if (pv && YAJL_IS_ARRAY(pv)) for(size_t j=0;j<YAJL_GET_ARRAY(pv)->len;j++) {
        yajl_val p=YAJL_GET_ARRAY(pv)->values[j];
        if(!YAJL_IS_STRING(p)) throw std::runtime_error("probe must be string");
        probes.emplace_back(YAJL_GET_STRING(p));
    }
    auto *ms=new modsecurity::ModSecurity(); ms->setConnectorInformation("opal-reference-v1"); ms->setServerLogCb(log_cb, modsecurity::TextLogProperty);
    auto *rs=new modsecurity::RulesSet(); int loaded=rs->load(rules.c_str());
    std::ostringstream out; out << "{\"engine\":\"libmodsecurity\",\"version\":" << quote(ms->whoAmI()) << ",\"accepted\":" << (loaded>=0?"true":"false") << ",\"load_result\":"<<loaded<<",\"rejection_reason\":"<<quote(loaded<0?rs->m_parserError.str():"")<<",\"transactions\":[";
    yajl_val txs=get(root,"transactions"); if(!YAJL_IS_ARRAY(txs)) throw std::runtime_error("transactions must be an array");
    if(loaded>=0) for(size_t i=0;i<YAJL_GET_ARRAY(txs)->len;i++) {
        yajl_val tx=YAJL_GET_ARRAY(txs)->values[i]; Outcome obs;
        const long wait_ms = number(get(tx,"wait_ms"),0);
        if (wait_ms > 0) std::this_thread::sleep_for(std::chrono::milliseconds(wait_ms));
        modsecurity::Transaction t(ms,rs,&obs);
        auto field=[&](const char*k,const char*d){return str(get(tx,k),d);};
        long cp=number(get(tx,"client_port"),12345), sp=number(get(tx,"server_port"),80);
        auto sample=[&](){ std::ostringstream s; s << '{'; bool first=true; for(const auto &p:probes) { auto *v=tx_variable(t,p.substr(3)); if(!v) throw std::runtime_error("unsupported TX probe"); if(!first)s<<','; first=false; s<<quote(p)<<": ["; std::vector<const modsecurity::VariableValue*> values; v->evaluate(&values); for(size_t k=0;k<values.size();k++){if(k)s<<',';s<<quote(values[k]->getValue());} s<<']'; } s << '}'; return s.str(); };
        std::vector<std::string> observations;
        int conn=t.processConnection(field("client_ip","127.0.0.1").c_str(),(int)cp,field("server_ip","127.0.0.1").c_str(),(int)sp);
        observations.push_back(sample());
        int uri=t.processURI(field("uri","/").c_str(),field("method","GET").c_str(),field("version","1.1").c_str());
        observations.push_back(sample());
        yajl_val hs=get(tx,"request_headers");
        if(hs && YAJL_IS_ARRAY(hs)) for(size_t j=0;j<YAJL_GET_ARRAY(hs)->len;j++){auto p=YAJL_GET_ARRAY(hs)->values[j]; if(!YAJL_IS_ARRAY(p)||YAJL_GET_ARRAY(p)->len!=2) throw std::runtime_error("header must be pair"); auto a=YAJL_GET_ARRAY(p); t.addRequestHeader(str(a->values[0],"").c_str(),str(a->values[1],"").c_str());}
        int headers=t.processRequestHeaders();
        observations.push_back(sample());
        yajl_val body=get(tx,"request_body"); if(body&&YAJL_IS_ARRAY(body)) for(size_t j=0;j<YAJL_GET_ARRAY(body)->len;j++){std::string b=str(YAJL_GET_ARRAY(body)->values[j],""); t.appendRequestBody(reinterpret_cast<const unsigned char*>(b.data()),b.size());}
        int rb=t.processRequestBody();
        observations.push_back(sample());
        yajl_val rhs=get(tx,"response_headers");
        if(rhs && YAJL_IS_ARRAY(rhs)) for(size_t j=0;j<YAJL_GET_ARRAY(rhs)->len;j++){auto p=YAJL_GET_ARRAY(rhs)->values[j]; if(!YAJL_IS_ARRAY(p)||YAJL_GET_ARRAY(p)->len!=2) throw std::runtime_error("header must be pair"); auto a=YAJL_GET_ARRAY(p); t.addResponseHeader(str(a->values[0],"").c_str(),str(a->values[1],"").c_str());}
        int rh=t.processResponseHeaders((int)number(get(tx,"status"),200),field("protocol","HTTP/1.1"));
        observations.push_back(sample());
        yajl_val rbody=get(tx,"response_body"); if(rbody&&YAJL_IS_ARRAY(rbody)) for(size_t j=0;j<YAJL_GET_ARRAY(rbody)->len;j++){std::string b=str(YAJL_GET_ARRAY(rbody)->values[j],""); t.appendResponseBody(reinterpret_cast<const unsigned char*>(b.data()),b.size());}
        int rbb=t.processResponseBody(); modsecurity::ModSecurityIntervention it; bool intervened=t.intervention(&it); int log=t.processLogging();
        observations.push_back(sample());
        if(i) out << ',';
        out<<"{\"index\":"<<i<<",\"returns\":["<<conn<<','<<uri<<','<<headers<<','<<rb<<','<<rh<<','<<rbb<<','<<log<<"],\"intervention\":";
        if(intervened) out<<"{\"status\":"<<it.status<<",\"disruptive\":"<<(it.disruptive?"true":"false")<<",\"url\":"<<quote(it.url?it.url:"")<<",\"log\":"<<quote(it.log?it.log:"")<<"}";
        else out<<"null";
        out<<",\"logs\":["; for(size_t j=0;j<obs.logs.size();j++){if(j)out<<',';out<<quote(obs.logs[j]);} out<<"],\"probes\":["; for(size_t j=0;j<observations.size();j++){if(j)out<<',';out<<observations[j];} out<<"]}";
        if(intervened) { std::free(it.url); std::free(it.log); }
    }
    out<<"]}"; delete rs; delete ms; return out.str();
}
int main() {
    std::string line;
    while(std::getline(std::cin,line)) {
        yajl_val root=yajl_tree_parse(line.c_str(),nullptr,0);
        try { if(!root) throw std::runtime_error("invalid JSON"); std::cout<<run(root)<<'\n'; }
        catch(const std::exception&e) { std::cout<<"{\"error\":"<<quote(e.what())<<"}\n"; }
        if(root) yajl_tree_free(root);
        std::cout.flush();
    }
}

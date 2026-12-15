#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/intervention.h>
#include <iostream>
#include <string>
#include <vector>
#include <cstdlib>

struct Input {std::string label, type, uri, body; bool json;};
int main() {
 modsecurity::ModSecurity ms;
 std::cout << "VERSION " << ms.whoAmI() << "\n";
 const std::vector<Input> inputs={
 {"json-enabled","application/json","/fruit?pear=golden","{\"apple\":\"red\",\"banana\":\"yellow\"}",true},
 {"json-body-only","application/json","/fruit","{\"apple\":\"red\",\"banana\":\"yellow\"}",true},
 {"form-literal-json-prefix","application/x-www-form-urlencoded","/fruit?pear=golden","json.apple=red&json.banana=yellow",false},
 {"json-disabled","application/json","/fruit?pear=golden","{\"apple\":\"red\",\"banana\":\"yellow\"}",false},
 {"form","application/x-www-form-urlencoded","/fruit?pear=golden","apple=red&banana=yellow",false},
 {"query-only","application/json","/fruit?pear=golden","",false},
 {"json-nested-enabled","application/json","/fruit?pear=golden","{\"basket\":{\"apple\":\"red\"},\"banana\":\"yellow\"}",true}
 };
 for(const auto &in:inputs) {
  std::string rules="SecRuleEngine On\nSecRequestBodyAccess On\nSecAuditEngine Off\n";
  int id=810000;
  if(in.json) rules+="SecAction \"id:"+std::to_string(++id)+",phase:1,pass,log,ctl:requestBodyProcessor=JSON,msg:'activation JSON'\"\n";
  auto probe=[&](const std::string &var,const std::string &op) {
   rules+="SecRule "+var+" \""+op+"\" \"id:"+std::to_string(++id)+",phase:2,pass,log,t:none,msg:'probe "+var+" "+op+"',logdata:'name=%{MATCHED_VAR_NAME};value=%{MATCHED_VAR}'\"\n";
  };
  for(const std::string col:{"ARGS","ARGS_POST","ARGS_GET","ARGS_NAMES","ARGS_POST_NAMES","ARGS_GET_NAMES"}) {
   probe(col,"@rx .*");
   for(const std::string val:{"red","yellow","golden","apple","banana","pear","json.apple","json.banana","json.basket.apple"}) probe(col,"@streq "+val);
   for(int n=0;n<=3;++n) probe("&"+col,"@eq "+std::to_string(n));
   for(const std::string key:{"apple","banana","pear","json.apple","json.banana","json.basket.apple"}) {
    probe(col+":"+key,"@rx .*");
    probe("&"+col+":"+key,"@eq 0");
    probe("&"+col+":"+key,"@eq 1");
   }
  }
  for(const std::string v:{"REQBODY_PROCESSOR","REQBODY_ERROR","REQBODY_PROCESSOR_ERROR","ARGS","ARGS_POST","ARGS_NAMES","ARGS_POST_NAMES","ARGS:json.apple","ARGS_POST:json.apple","ARGS:apple","ARGS_POST:apple","ARGS_NAMES:json.apple","ARGS_POST_NAMES:json.apple","ARGS_NAMES:apple","ARGS_POST_NAMES:apple"})
   rules+="SecAction \"id:"+std::to_string(++id)+",phase:2,pass,log,msg:'macro "+v+"=[%{"+v+"}]'\"\n";
  modsecurity::RulesSet rs;
  int loaded=rs.load(rules.c_str());
  std::cout << "CASE " << in.label << "\nRULES_BEGIN\n" << rules << "RULES_END\nLOAD " << loaded << " ERROR " << rs.getParserError() << "\n";
  if(loaded<0) return 2;
  modsecurity::Transaction tx(&ms,&rs,nullptr);
  std::cout << "INPUT uri=" << in.uri << " type=" << in.type << " body=" << in.body << "\n";
  std::cout << "CONNECTION " << tx.processConnection("127.0.0.1",12345,"127.0.0.1",8080) << "\n";
  std::cout << "URI " << tx.processURI(in.uri.c_str(),"POST","1.1") << "\n";
  std::cout << "HEADER host " << tx.addRequestHeader("Host","local.fixture") << "\n";
  std::cout << "HEADER type " << tx.addRequestHeader("Content-Type",in.type) << "\n";
  std::cout << "HEADER length " << tx.addRequestHeader("Content-Length",std::to_string(in.body.size())) << "\n";
  std::cout << "HEADERS " << tx.processRequestHeaders() << "\n";
  std::cout << "APPEND " << tx.appendRequestBody(reinterpret_cast<const unsigned char*>(in.body.data()),in.body.size()) << "\n";
  std::cout << "BODY " << tx.processRequestBody() << "\n";
  modsecurity::ModSecurityIntervention iv={}; iv.status=200;
  std::cout << "INTERVENTION " << tx.intervention(&iv) << " status=" << iv.status << " disruptive=" << iv.disruptive << "\n";
  if(iv.url) free(iv.url);
  if(iv.log) free(iv.log);
  for(const auto &m:tx.m_rulesMessages) std::cout << "MESSAGE id=" << m.m_rule.m_ruleId << " phase=" << m.getPhase() << " msg=" << m.m_message << " data=" << m.m_data << " match=" << m.m_match << "\n";
 }
}

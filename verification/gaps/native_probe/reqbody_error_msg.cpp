#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
using namespace modsecurity;
int main(int argc,char**argv){
 ModSecurity ms; ms.setConnectorInformation("native-observation-probe");
 RulesSet rules;
 std::string mode = argc>1 ? argv[1] : "full";
 const char* ctl = mode=="noctl" ? "" : "SecRule REQUEST_HEADERS:Content-Type \"@streq application/json\" \"id:1,phase:1,pass,nolog,ctl:requestBodyProcessor=JSON\"\n";
 std::string text="SecRuleEngine On\n"; text+=ctl;
 if(mode=="sequence") {
   text += "SecRule REQBODY_ERROR \"@gt 0\" \"id:5,phase:2,deny,status:424,log,msg:'ERR:%{REQBODY_ERROR_MSG}'\"\n";
   text += "SecRule REQBODY_ERROR \"@eq 0\" \"id:6,phase:2,deny,status:425,log,msg:'RESET:%{REQBODY_ERROR_MSG}'\"\n";
 } else if(mode!="msg") text += "SecRule REQBODY_ERROR \"@gt 0\" \"id:2,phase:2,deny,status:421,log,msg:'ERR_TRUE'\"\n";
 if(mode!="error" && mode!="noctl" && mode!="sequence") text += "SecRule REQBODY_ERROR_MSG \"@gt 0\" \"id:3,phase:2,deny,status:422,log,msg:'MSG_NONEMPTY:%{REQBODY_ERROR_MSG}'\"\n";
 if(mode!="error" && mode!="noctl" && mode!="sequence") text += "SecRule REQBODY_ERROR_MSG \"@eq 0\" \"id:4,phase:2,deny,status:423,log,msg:'MSG_EMPTY'\"\n";
 int loaded=rules.load(text.c_str()); std::cout<<"LOAD_RETURN="<<loaded<<" PARSER_ERROR="<<rules.getParserError()<<"\n";
 if (mode == "sequence") {
   // Reuse this RulesSet across two fresh transactions: malformed JSON, then valid JSON.
   for (int i=0; i<2; ++i) {
     const char *body = i == 0 ? "abcdef" : "{\"fruit\":\"apple\"}";
     Transaction tx(&ms,&rules,nullptr);
     tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
     tx.processURI("/","HTTP/1.1","1.1");
     tx.addRequestHeader("Host","localhost");
     tx.addRequestHeader("Content-Type","application/json");
     tx.processRequestHeaders();
     tx.appendRequestBody((const unsigned char*)body,std::string(body).size());
     int rc=tx.processRequestBody(); ModSecurityIntervention it{};
     bool has=tx.intervention(&it);
     std::cout << "SEQUENCE_INDEX=" << i << " BODY=" << body
       << " process_body=" << rc << " intervention=" << has;
     if(has) std::cout << " status=" << it.status << " log=" << (it.log?it.log:"<null>");
     std::cout << "\n";
   }
   return 0;
 }
 const char* names[]={"fruit_json","abcdef_json","absent_body","empty_body"};
 const char* bodies[]={"{\"fruit\":\"apple\"}","abcdef","",""};
 for(int i=0;i<4;i++) {Transaction tx(&ms,&rules,nullptr); tx.processConnection("127.0.0.1",12345,"127.0.0.1",80); tx.processURI("/","HTTP/1.1","1.1");tx.addRequestHeader("Host","localhost"); if(i<2)tx.addRequestHeader("Content-Type","application/json"); if(i==3)tx.addRequestHeader("Content-Type","application/json"); tx.processRequestHeaders(); if(i!=2)tx.appendRequestBody((const unsigned char*)bodies[i],std::string(bodies[i]).size()); int rc=tx.processRequestBody(); ModSecurityIntervention it{}; bool has=tx.intervention(&it); std::cout<<"CASE="<<names[i]<<" body_len="<<std::string(bodies[i]).size()<<" process_body="<<rc<<" intervention="<<has; if(has)std::cout<<" status="<<it.status<<" log="<<(it.log?it.log:"<null>");std::cout<<"\n"; }
}

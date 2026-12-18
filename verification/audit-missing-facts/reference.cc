#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <fstream>
#include <iostream>
void logcb(void *,const void *m){std::cout<<"SERVER_LOG "<<static_cast<const char*>(m)<<"\n";}
int main(int argc,char **argv){
 if(argc!=4)return 2;
 std::ifstream in(argv[1]);std::string config((std::istreambuf_iterator<char>(in)),{});
 modsecurity::ModSecurity engine;engine.setServerLogCb(logcb);modsecurity::RulesSet rules;
 std::cout<<engine.whoAmI()<<"\nLOAD "<<rules.load(config.c_str(),"willow-schedule")<<" diagnostics="<<rules.getParserError()<<"\n";
 const char* uris[]={"/allow-log","/plain","/stop-log","/status-log","/plain","/status-log"};int statuses[]={200,200,429,429,429,200};
 for(int n=0;n<6;n++){
  std::string id="willow-"+std::to_string(n);modsecurity::Transaction tx(&engine,&rules,id.c_str(),nullptr);
  std::cout<<"TX "<<id<<" uri="<<uris[n]<<" status="<<statuses[n];
  if(std::string(argv[3])!="connection")std::cout<<" connection="<<tx.processConnection("192.0.2.51",8513,"192.0.2.52",8081);
  std::cout<<" uri_return="<<tx.processURI(uris[n],"POST","1.1");
  tx.addRequestHeader("Host","willow.invalid");tx.setRequestHostName("willow.invalid");
  tx.addRequestHeader("X-Cedar","north");tx.addRequestHeader("X-Cedar","south");tx.addRequestHeader("x-willow",id);
  std::cout<<" request_headers="<<tx.processRequestHeaders();
  std::cout<<" attach_request="<<tx.appendRequestBody((const unsigned char*)"willow\nleaf",11)<<" request_body="<<tx.processRequestBody();
  if(std::string(argv[3])!="response") {tx.addResponseHeader("Content-Type","text/plain");tx.addResponseHeader("X-Cedar","east");tx.addResponseHeader("X-Cedar",id);tx.addResponseHeader("x-willow","west");}
  std::cout<<" response_headers="<<tx.processResponseHeaders(statuses[n],"1.1");
  std::cout<<" attach_body="<<tx.appendResponseBody((const unsigned char*)"branch\ncone",11)<<" response_body="<<tx.processResponseBody()<<" logging="<<tx.processLogging();
  modsecurity::ModSecurityIntervention it{};it.status=200;std::cout<<" intervention="<<tx.intervention(&it)<<" status="<<it.status<<"\n";
 }
}

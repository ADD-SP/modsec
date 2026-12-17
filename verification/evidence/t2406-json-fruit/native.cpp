#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <fstream>
#include <iostream>
#include <sstream>
#include <map>
#include <memory>
std::string read(const std::string&p){std::ifstream f(p,std::ios::binary);return {std::istreambuf_iterator<char>(f),{}};}
int main(int argc,char**argv){if(argc!=2)return 2;std::string p=argv[1];modsecurity::ModSecurity ms;std::cout<<"runtime="<<ms.whoAmI()<<"\n";std::map<std::string,std::unique_ptr<modsecurity::RulesSet>> rules;
for(auto parts:{"AZ","ACEZ"}){auto r=std::make_unique<modsecurity::RulesSet>();int rc=r->loadFromUri((p+"/fixtures/"+parts+".conf").c_str());std::cout<<"load "<<parts<<" "<<rc<<"\n";if(rc<0){std::cout<<r->m_parserError.str();return 3;}rules[parts]=std::move(r);}
std::ifstream in(p+"/fixtures/cases.tsv");std::string line;
while(std::getline(in,line)){std::stringstream row(line);std::string id,parts,req,res;std::getline(row,id,'\t');std::getline(row,parts,'\t');std::getline(row,req,'\t');std::getline(row,res,'\t');modsecurity::Transaction tx(&ms,rules.at(parts).get(),id.c_str(),nullptr);std::cout<<"tx="<<id;
auto phase=[&](const char*n,int rc){std::cout<<" "<<n<<"="<<rc;};
phase("connection",tx.processConnection("192.0.2.31",6131,"192.0.2.32",8081));phase("uri",tx.processURI(("/fruit/"+id).c_str(),"POST","1.1"));tx.setRequestHostName("basket.invalid");tx.addRequestHeader("Host","basket.invalid");tx.addRequestHeader("Content-Type","text/plain");phase("p1",tx.processRequestHeaders());
if(req!="-"){auto b=read(p+"/fixtures/"+req);phase("append_request",tx.appendRequestBody(reinterpret_cast<const unsigned char*>(b.data()),b.size()));}phase("p2",tx.processRequestBody());tx.addResponseHeader("Content-Type","text/plain");phase("p3",tx.processResponseHeaders(202,"HTTP/1.1"));if(res!="-"){auto b=read(p+"/fixtures/"+res);phase("append_response",tx.appendResponseBody(reinterpret_cast<const unsigned char*>(b.data()),b.size()));}phase("p4",tx.processResponseBody());phase("p5",tx.processLogging());std::cout<<"\n";
}}

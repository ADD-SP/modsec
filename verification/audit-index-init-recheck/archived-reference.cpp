#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <thread>
#include <vector>
using namespace modsecurity;
int main(int argc,char**argv){
 std::filesystem::path p=argv[1]; std::string test=argv[2];
 if(test=="directory-primary") std::filesystem::create_directory(p/"index.log");
 if(test=="directory-secondary") std::filesystem::create_directory(p/"second.log");
 if(test=="missing-storage-parent") {}
 if(test=="blocked-storage-parent"){std::ofstream(p/"blocked")<<"garden\n";}
 std::string extra="";
 if(test=="directory-secondary") extra="SecAuditLog2 second.log\n";
 if(test=="missing-storage-parent") extra="SecAuditLogStorageDir missing/records\n";
 if(test=="blocked-storage-parent") extra="SecAuditLogStorageDir blocked/records\n";
 std::string conf="SecRuleEngine On\nSecAuditEngine On\nSecAuditLogType Concurrent\nSecAuditLogParts AZ\nSecAuditLog "+(p/"index.log").string()+"\nSecAuditLogStorageDir "+(p/"records").string()+"\n"+extra;
 ModSecurity*m=msc_init(); RulesSet*r=msc_create_rules_set(); const char*e=nullptr; int rc=msc_rules_add(r,conf.c_str(),&e); std::cout<<"rules="<<rc<<" version="<<msc_who_am_i(m)<<"\n"; if(e)std::cout<<"error="<<e<<"\n";
 if(rc==0){std::vector<std::thread> ts; for(int i=0;i<2;i++)ts.emplace_back([&,i]{std::string id=i?"pear":"apple";auto*t=msc_new_transaction_with_id(m,r,id.c_str(),nullptr); msc_process_connection(t,"192.0.2.1",1234,"192.0.2.2",80);msc_process_uri(t,"/garden","GET","1.1");msc_process_request_headers(t);msc_process_request_body(t);msc_process_response_headers(t,200,"HTTP/1.1");msc_process_response_body(t);int l=msc_process_logging(t);std::cout<<id<<" logging="<<l<<"\n";msc_transaction_cleanup(t);});for(auto&x:ts)x.join();}
 msc_rules_cleanup(r);msc_cleanup(m);return 0;
}

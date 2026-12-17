#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
std::string hex(const std::string&s){std::ostringstream o;for(unsigned char c:s)o<<std::hex<<std::setfill('0')<<std::setw(2)<<(int)c;return o.str();}
int main(int argc,char**argv){if(argc!=2)return 2;std::string root=argv[1];modsecurity::ModSecurity e;std::cerr<<e.whoAmI()<<"\n";
std::ifstream manifest(root+"/cases.txt");std::string name;
while(std::getline(manifest,name))for(std::string mode:{"text","file","include"}){
std::cout<<"CASE\t"<<name<<"\t"<<mode<<"\n";modsecurity::RulesSet r;
std::string path=root+"/"+name+(mode=="include"?".root":".conf");std::ifstream in(path,std::ios::binary);std::string source((std::istreambuf_iterator<char>(in)),{});
int n= mode=="text"?r.load(source.c_str()):r.loadFromUri(path.c_str());
std::cout<<"LOAD\t"<<(n<0?"ERR":"OK")<<"\t"<<n<<"\n";
if(n<0){std::cout<<"ERROR\t"<<hex(r.getParserError())<<"\n";continue;}
int index=0; for(auto pair:{std::make_pair("PUT","/apricot"),std::make_pair("GET","/apricot"),std::make_pair("PUT","/date"),std::make_pair("PUT","/apricot")}){
std::cout<<"TX\t"<<index++<<"\t"<<pair.first<<"\t"<<pair.second<<"\n";modsecurity::Transaction t(&e,&r,nullptr);
std::cout<<"STAGE\tconnection\t"<<t.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
std::cout<<"STAGE\turi\t"<<t.processURI(pair.second,pair.first,"1.1")<<"\n";
auto dump=[&](const char*stage,int result){std::cout<<"STAGE\t"<<stage<<"\t"<<result<<"\n";for(const auto&m:t.m_rulesMessages){std::cout<<"MSG\t"<<stage<<"\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\t";bool first=true;for(const auto&tag:m.m_tags){if(!first)std::cout<<",";first=false;std::cout<<hex(tag);}std::cout<<"\t"<<m.getPhase()<<"\t"<<hex(m.m_rule.getFileName())<<"\t"<<m.m_rule.getLineNumber()<<"\n";}};
dump("request_headers",t.processRequestHeaders());dump("request_body",t.processRequestBody());dump("response_headers",t.processResponseHeaders(200,"HTTP/1.1"));dump("response_body",t.processResponseBody());dump("logging",t.processLogging());
}}
}



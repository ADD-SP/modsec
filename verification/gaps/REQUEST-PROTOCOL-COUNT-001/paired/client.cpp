#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <sstream>
#include <iostream>
#include <iomanip>
#include <vector>
std::string read(const std::string& path){std::ifstream f(path);if(!f)throw std::runtime_error("open "+path);return {std::istreambuf_iterator<char>(f),{}};}
std::string hex(const std::string& s){std::ostringstream out;for(unsigned char c:s)out<<std::hex<<std::setfill('0')<<std::setw(2)<<(unsigned)c;return out.str();}
std::vector<std::string> split(const std::string& line){std::vector<std::string> v;std::string s;std::istringstream in(line);while(std::getline(in,s,'\t'))v.push_back(s);return v;}
int main(int argc,char**argv){
 if(argc!=2)return 2;
 std::string root=argv[1];modsecurity::ModSecurity engine;
 std::cerr<<"RUNTIME\t"<<engine.whoAmI()<<"\n";
 std::istringstream manifest(read(root+"/manifest.txt"));std::string name;
 while(std::getline(manifest,name)){
  std::cout<<"CASE\t"<<name<<"\n";modsecurity::RulesSet rules;
  int loaded=rules.loadFromUri((root+"/"+name+".rules").c_str());
  std::cout<<"NATIVE_LOAD_RETURN\t"<<loaded<<"\nPARSER_ERROR_HEX\t"<<hex(rules.getParserError())<<"\n";
  if(loaded<0){std::cout<<"LOAD\tERROR\t"<<rules.getParserError()<<"\n";continue;}
  std::cout<<"LOAD\tOK\n";
  std::istringstream cases(read(root+"/cases.tsv"));std::string line;int index=0;
  while(std::getline(cases,line)){auto f=split(line);if(f.size()!=4)return 3;
   std::cout<<"TX\t"<<index++<<"\t"<<f[0]<<"\n";modsecurity::Transaction tx(&engine,&rules,nullptr);
   std::cout<<"RETURN\tconnection\t"<<tx.processConnection("127.0.0.1",12345,"127.0.0.1",80)<<"\n";
   // Public header misnames the second parameter; implementation is URI, method, version.
   if(f[3]=="ABSENT") std::cout<<"RETURN\turi\tNOT_CALLED\n"; else std::cout<<"RETURN\turi\t"<<tx.processURI(f[2].c_str(),f[1].c_str(),f[3]=="EMPTY" ? "" : f[3].c_str())<<"\n";
   std::cout<<"RETURN\theaders\t"<<tx.processRequestHeaders()<<"\n";
   std::cout<<"RETURN\tbody\t"<<tx.processRequestBody()<<"\n";
   std::cout<<"RETURN\tresponse-headers\t"<<tx.processResponseHeaders(200,"HTTP/1.1")<<"\n";
   std::cout<<"RETURN\tresponse-body\t"<<tx.processResponseBody()<<"\n";
   std::cout<<"RETURN\tlogging\t"<<tx.processLogging()<<"\n";
   for(const auto&m:tx.m_rulesMessages)std::cout<<"MESSAGE\t"<<m.m_rule.m_ruleId<<"\t"<<hex(m.m_message)<<"\t"<<hex(m.m_data)<<"\n";
  }
 }
}

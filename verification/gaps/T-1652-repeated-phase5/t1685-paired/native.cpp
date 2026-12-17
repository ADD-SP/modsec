#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <fstream>
#include <iostream>
#include <sstream>
using namespace modsecurity;
void snapshot(Transaction& t) {
 for(auto key:{"counter","selected"}){auto v=t.m_collections.m_tx_collection->resolveFirst(key);std::cout<<" "<<key<<"="<<(v?*v:"<none>");}
 std::cout<<" messages="<<t.m_rulesMessages.size();
 for(auto& m:t.m_rulesMessages)std::cout<<" ["<<m.m_message<<"|"<<m.m_data<<"]";
 std::cout<<"\n";
}
int main(int argc,char**argv){if(argc!=3)return 2;ModSecurity e;std::cout<<"version="<<e.whoAmI()<<"\n";RulesSet r;std::cout<<"load="<<r.loadFromUri(argv[1])<<" error="<<r.getParserError()<<"\n";std::ifstream in(argv[2]);std::string line;while(std::getline(in,line)){std::istringstream row(line);std::string label,method,body;std::getline(row,label,'\t');std::getline(row,method,'\t');std::getline(row,body);Transaction t(&e,&r,nullptr);std::cout<<"case="<<label<<" method="<<method<<" body="<<body<<"\n";
std::cout<<"connection="<<t.processConnection("127.0.0.1",1,"127.0.0.1",80)<<" uri="<<t.processURI("/fruit",method.c_str(),"HTTP/1.1")<<" p1="<<t.processRequestHeaders()<<" p2="<<t.processRequestBody();t.addResponseHeader("Content-Type","text/plain");std::cout<<" p3="<<t.processResponseHeaders(200,"HTTP/1.1");std::cout<<" append="<<t.appendResponseBody((const unsigned char*)body.data(),body.size())<<" p4="<<t.processResponseBody()<<"\n";snapshot(t);for(int i=1;i<=4;i++){std::cout<<"call="<<i<<" api=processLogging result="<<t.processLogging();snapshot(t);}}
}

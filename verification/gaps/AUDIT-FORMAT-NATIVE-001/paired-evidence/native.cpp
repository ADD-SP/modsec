#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rule_with_actions.h>
#include <fstream>
#include <iostream>
#include <string>
void observe(modsecurity::Transaction &tx, const char *phase, int result) {
 std::cout << phase << " return=" << result << " messages=";
 for (const auto &m : tx.m_rulesMessages) std::cout << m.m_rule.m_ruleId << ':' << m.m_message << ',';
 std::cout << '\n';
}
int main(int argc, char **argv) {
 if(argc!=3)return 2;
 modsecurity::ModSecurity engine;
 std::cout << "runtime=" << engine.whoAmI() << '\n';
 modsecurity::RulesSet rules;
 int loaded=rules.loadFromUri(argv[1]);
 std::cout << "load=" << loaded << " error=" << rules.getParserError() << '\n';
 if(loaded<0)return 0;
 std::ifstream input(argv[2]);std::string row;
 while(std::getline(input,row)) {
 auto tab=row.find('\t');std::string id=row.substr(0,tab),fruit=row.substr(tab+1);
 std::cout << "tx=" << id << " fruit=" << fruit << '\n';
 modsecurity::Transaction tx(&engine,&rules,id.c_str(),nullptr);
 observe(tx,"connection",tx.processConnection("198.51.100.41",7241,"198.51.100.42",8087));
 observe(tx,"uri",tx.processURI("/basket/apricot?slot=9","OPTIONS","1.1"));
 tx.addRequestHeader("Host","basket.invalid");tx.addRequestHeader("X-Harvest",fruit);
 observe(tx,"p1",tx.processRequestHeaders());observe(tx,"p2",tx.processRequestBody());
 tx.addResponseHeader("Content-Type","text/plain");
 observe(tx,"p3",tx.processResponseHeaders(202,"HTTP/1.1"));observe(tx,"p4",tx.processResponseBody());
 observe(tx,"p5",tx.processLogging());
 }
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
int main(){
  for (const std::string text : {
    "SecWebAppId OrchardBlue\nsEcReQuEsTbOdYaCcEsS oFf\nsEcReQuEsTbOdYlImIt 12345\nsEcReQuEsTbOdYnOfIlEsLiMiT 6789\nsEcReQuEsTbOdYlImItAcTiOn pRoCeSsPaRtIaL\nsEcReSpOnSeBoDyAcCeSs oN\nsEcReSpOnSeBoDyLiMiT 54321\nsEcReSpOnSeBoDyLiMiTaCtIoN rEjEcT\n",
    "SecRequestBodyLimitAction Perhaps\n",
    "SecRequestBodyLimti 10\n"
  }) { modsecurity::RulesSet rules; int n=rules.load(text.c_str()); std::cout<<"LOAD="<<n<<" ERR="<<rules.getParserError()<<"\n"; }
}

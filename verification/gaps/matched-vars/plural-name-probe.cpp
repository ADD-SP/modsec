#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>
#include <string>
#include <cstdlib>
static void logcb(void *, const void *p) { std::cout << "LOG " << static_cast<const char *>(p) << '\n'; }
static void run(const std::string &label, const std::string &body) {
    modsecurity::ModSecurity engine;
    engine.setServerLogCb(logcb);
    modsecurity::RulesSet rules;
    std::string text = "SecRuleEngine On\nSecAuditEngine Off\n" + body;
    std::cout << "CASE " << label << "\nRULES_BEGIN\n" << text << "RULES_END\n";
    int load=rules.load(text.c_str());
    std::cout << "LOAD " << load << " ERROR " << rules.getParserError() << '\n';
    if (load < 0) return;
    for (const char *uri: {"/fruit?apple=pear", "/fruit?orange=lime", "/fruit?apple=pear"}) {
        modsecurity::Transaction tx(&engine,&rules,nullptr);
        std::cout << "TX " << uri << '\n';
        int c=tx.processConnection("127.0.0.1",12345,"127.0.0.1",80);
        int u=tx.processURI(uri,"GET","1.1");
        int h=tx.processRequestHeaders();
        modsecurity::ModSecurityIntervention it{}; it.status=200;
        bool active=tx.intervention(&it);
        std::cout << "RESULT connection="<<c<<" uri="<<u<<" headers="<<h<<" intervention="<<active<<" disruptive="<<it.disruptive<<" status="<<it.status<<'\n';
        if(it.log) {std::cout << "INTERVENTION_LOG " << it.log << '\n'; free(it.log);}
        if(it.url) free(it.url);
    }
}
int main() {
    modsecurity::ModSecurity version; std::cout << "VERSION " << version.whoAmI() << '\n';
    for (const std::string target: {"MATCHED_VARS_NAMES","MATCHED_VARS","MATCHED_VAR_NAME"}) {
        for(const std::string expected: {"ARGS:apple","pear","ARGS:orange"}) {
            for(const std::string tail: {"GET","POST"}) {
                run(target+":"+expected+":tail="+tail,
                    "SecRule ARGS:apple \"@streq pear\" \"id:592001,phase:1,deny,status:419,log,msg:'fruit chain',t:none,chain\"\n"
                    "SecRule "+target+" \"@streq "+expected+"\" \"t:none,chain\"\n"
                    "SecRule REQUEST_METHOD \"@streq "+tail+"\" \"t:none\"\n");
            }
        }
        run(target+":independent-any",
            "SecRule ARGS:apple \"@streq pear\" \"id:592005,phase:1,pass,log,msg:'fruit seed',t:none\"\n"
            "SecRule "+target+" \"@rx .\" \"id:592006,phase:1,deny,status:422,log,msg:'independent any',t:none\"\n");
        run(target+":fresh-context",
            "SecRule REQUEST_METHOD \"@streq GET\" \"id:592007,phase:1,deny,status:423,log,msg:'fresh context',t:none,chain\"\n"
            "SecRule "+target+" \"@streq ARGS:apple\" \"t:none\"\n");
        run(target+":independent",
            "SecRule ARGS:apple \"@streq pear\" \"id:592002,phase:1,pass,log,msg:'fruit seed',t:none\"\n"
            "SecRule "+target+" \"@streq ARGS:apple\" \"id:592003,phase:1,deny,status:420,log,msg:'independent name',t:none\"\n"
            "SecRule "+target+" \"@streq pear\" \"id:592004,phase:1,deny,status:421,log,msg:'independent value',t:none\"\n");
    }
}

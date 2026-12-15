#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <iostream>
#include <string>

static int run(const char *name, const std::string &updates,
               const std::string &expected, int status) {
    const std::string source =
        "SecRuleEngine On\n" + updates +
        "SecRule TX:fruit \"@streq " + expected +
        "\" \"id:82803,phase:2,deny,status:" + std::to_string(status) +
        ",msg:'" + name + "_label'\"\n";
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    const int loaded = rules.load(source.c_str());
    if (loaded < 0) {
        std::cerr << name << " load error: " << rules.getParserError() << '\n';
        return 1;
    }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
    tx.processURI("/synthetic", "GET", "HTTP/1.1");
    const int headers = tx.processRequestHeaders();
    const int phase2 = tx.processRequestBody();
    modsecurity::ModSecurityIntervention intervention{};
    const int hit = tx.intervention(&intervention);
    std::cout << name << " load=" << loaded << " headers=" << headers
              << " phase2=" << phase2 << " hit=" << hit
              << " status=" << intervention.status << '\n';
    return hit == 1 && intervention.status == status ? 0 : 1;
}

int main() {
    int result = 0;
    result |= run("nonnumeric_plus",
                  "SecAction \"id:82801,phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.fruit=+2\"\n",
                  "2", 451);
    result |= run("nonnumeric_minus",
                  "SecAction \"id:82802,phase:1,pass,nolog,setvar:TX.fruit=plum,setvar:TX.fruit=-2\"\n",
                  "-2", 452);
    result |= run("missing_plus",
                  "SecAction \"id:82805,phase:1,pass,nolog,setvar:TX.fruit=+2\"\n",
                  "2", 453);
    result |= run("literal_control",
                  "SecAction \"id:82806,phase:1,pass,nolog,setvar:TX.fruit=pear,setvar:TX.fruit=2\"\n",
                  "2", 454);
    return result;
}

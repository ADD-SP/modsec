#include <filesystem>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rule_message.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

static std::string hex(const std::string &s) {
    std::ostringstream out;
    for (unsigned char c : s) out << std::hex << std::setw(2) << std::setfill('0') << (int)c;
    return out.str();
}
static bool run(const std::string &name, const std::string &source, bool file,
                const std::filesystem::path &path, bool controls = true) {
    modsecurity::ModSecurity engine;
    engine.setConnectorInformation("offline-t1709-probe");
    modsecurity::RulesSet rules;
    const int loaded = file ? rules.loadFromUri(path.c_str()) : rules.load(source.c_str());
    std::cout << name << " mode=" << (file ? "file" : "memory") << " load=" << loaded;
    if (loaded < 0) {
        std::cout << " parser_error_hex=" << hex(rules.getParserError()) << '\n';
        return false;
    }
    bool okay = true;
    const std::vector<int> patch_ids = controls ? std::vector<int>{87501, 87502, 87503, 87421}
                                                : std::vector<int>{87421};
    const std::vector<int> get_ids = controls ? std::vector<int>{87502} : std::vector<int>{};
    for (const char *method : {"PATCH", "GET", "PATCH"}) {
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processConnection("127.0.0.1", 12345, "127.0.0.1", 80);
        tx.processURI("/orchard", method, "1.1");
        const int rc = tx.processRequestHeaders();
        std::cout << " method=" << method << ":rc=" << rc << ":messages=" << tx.m_rulesMessages.size();
        const auto &expected = std::string(method) == "PATCH" ? patch_ids : get_ids;
        if (tx.m_rulesMessages.size() != expected.size()) okay = false;
        size_t index = 0;
        for (const auto &m : tx.m_rulesMessages) {
            std::cout << ":item=" << m.m_rule.m_ruleId << ',' << hex(m.m_message) << ',' << hex(m.m_data);
            if (index >= expected.size() || m.m_rule.m_ruleId != expected[index] || !m.m_data.empty()) okay = false;
            ++index;
        }
    }
    std::cout << '\n';
    return okay;
}
int main() {
    const std::vector<std::string> labels = {
        "quince-8!#2", "pomelo.note_6!", "rambutan", "guava,durian"};
    const std::filesystem::path fixture_dir = "verification/gaps/evidence/T-1709/fixtures";
    std::filesystem::create_directories(fixture_dir);
    unsigned groups = 0;
    unsigned failures = 0;
    for (const std::string prefix : {"\n", "\r\n"}) {
        for (const std::string ending : {"", "\n", "\r\n"}) {
            for (const auto &label : labels) {
                const std::string name = "continued-" + label + "-p" + std::to_string(prefix.size()) + "-e" + std::to_string(ending.size());
                const std::string source =
                    "SecRuleEngine On\n"
                    "SecRule REQUEST_METHOD \"@streq PATCH\" \"id:87501,phase:1,pass,log,msg:'apple',setvar:tx.fruit=pear\"\n"
                    "SecRule REQUEST_URI \"@streq /orchard\" \"id:87502,phase:1,pass,log,msg:'plum'\"\n"
                    "SecRule TX:fruit \"@streq pear\" \"id:87503,phase:1,pass,log,msg:'readback'\"\n" +
                    std::string("SecRule REQUEST_METHOD ") + "\\" + prefix +
                    "  \"@streq PATCH\" \"id:87421,phase:1,pass,log,msg:'" + label + "\"" + ending;
                const auto fixture = fixture_dir / (name + ".conf");
                {
                    std::ofstream f(fixture, std::ios::binary);
                    f.write(source.data(), (std::streamsize)source.size());
                }
                for (bool file : {false, true}) {
                    ++groups;
                    if (!run(name, source, file, fixture)) ++failures;
                }
            }
        }
    }
    const std::string public_minimal =
        "SecRuleEngine On\n"
        "SecRule REQUEST_METHOD \\\n"
        "  \"@streq PATCH\" \"id:87421,phase:1,pass,log,msg:'quince-8!#2\"";
    const auto original_fixture = fixture_dir / "public-minimal.conf";
    {
        std::ofstream f(original_fixture, std::ios::binary);
        f.write(public_minimal.data(), (std::streamsize)public_minimal.size());
    }
    for (bool file : {false, true}) {
        ++groups;
        if (!run("public-minimal", public_minimal, file, original_fixture, false)) ++failures;
    }
    std::cerr << "groups=" << groups << " failures=" << failures << '\n';
    return failures == 0 ? 0 : 1;
}

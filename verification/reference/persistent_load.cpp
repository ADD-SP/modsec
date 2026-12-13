// Offline persistent rule-load worker for trusted local synthetic fixtures.
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <memory>
#include <string>

static bool read_field(std::string &s) {
    std::string n;
    if (!std::getline(std::cin, n)) return false;
    try { auto size = static_cast<size_t>(std::stoull(n)); s.resize(size); }
    catch (...) { return false; }
    return s.empty() || static_cast<bool>(std::cin.read(&s[0], static_cast<std::streamsize>(s.size())));
}
static void write_field(const std::string &s) {
    std::cout << s.size() << '\n';
    std::cout.write(s.data(), static_cast<std::streamsize>(s.size()));
}
int main() {
    modsecurity::ModSecurity engine;
    std::string id, rules;
    while (read_field(id)) {
        if (!read_field(rules)) return 2;
        std::unique_ptr<modsecurity::RulesSet> set(new modsecurity::RulesSet());
        const int rc = set->load(rules.c_str());
        write_field(id);
        write_field(std::to_string(rc));
        write_field(set->getParserError());
        std::cout.flush();
    }
}

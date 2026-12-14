#define PCRE2_CODE_UNIT_WIDTH 8
#include <pcre2.h>
#include <iostream>
#include <string>

static bool decode(const std::string &hex, std::string &out) {
    if (hex.size() % 2) return false;
    out.clear();
    for (size_t i = 0; i < hex.size(); i += 2) {
        unsigned value = 0;
        try { value = std::stoul(hex.substr(i, 2), nullptr, 16); }
        catch (...) { return false; }
        out.push_back(static_cast<char>(value));
    }
    return true;
}

int main() {
    std::string pattern_hex, subject_hex, pattern, subject;
    if (!std::getline(std::cin, pattern_hex) || !std::getline(std::cin, subject_hex) ||
        !decode(pattern_hex, pattern) || !decode(subject_hex, subject)) return 3;
    int error = 0;
    PCRE2_SIZE offset = 0;
    pcre2_code *code = pcre2_compile(reinterpret_cast<PCRE2_SPTR>(pattern.data()),
        pattern.size(), 0, &error, &offset, nullptr);
    if (!code) return 2;
    pcre2_match_data *data = pcre2_match_data_create_from_pattern(code, nullptr);
    int result = pcre2_match(code, reinterpret_cast<PCRE2_SPTR>(subject.data()),
        subject.size(), 0, 0, data, nullptr);
    pcre2_match_data_free(data);
    pcre2_code_free(code);
    return result >= 0 ? 0 : result == PCRE2_ERROR_NOMATCH ? 1 : 4;
}

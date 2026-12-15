#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <iostream>
#include <string>
#include <vector>
int main() {
  const std::vector<std::pair<std::string, std::string>> cases = {
    {"lf", "SecComponentSignature \"Apple\nPear/1\"\n"},
    {"crlf", "SecComponentSignature \"Apple\r\nPear/1\"\r\n"},
    {"hash", "SecComponentSignature \"literal#mark/1\"\n"},
    {"backslash-lf", "SecComponentSignature \"Apple\\\nPear/1\"\n"},
    {"single", "SecComponentSignature \"Apple/Pear/1\"\n"},
    {"unknown-after", "SecComponentSignature \"Apple\nPear/1\"\nBogusDirective x\n"},
  };
  for (const auto &[name, source] : cases) {
    modsecurity::RulesSet rules;
    int rc = rules.load(source.c_str(), name);
    std::cout << name << " rc=" << rc << " error=" << rules.m_parserError.str();
    for (const auto &component : rules.m_components) std::cout << " value=[" << component << "]";
    std::cout << "\n";
  }
}

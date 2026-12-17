// Ordinary ASCII component comparison; no rules, transactions or network traffic.
#include <iostream>
#include <string>
#include "src/actions/transformations/base64_decode.h"
#include "modsecurity/modsecurity.h"

int main() {
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::actions::transformations::Base64Decode decoder("base64Decode");
    std::string input;
    while (std::getline(std::cin, input)) {
        // Transport escapes represent only plain line-layout characters.
        std::string value;
        for (size_t i = 0; i < input.size(); ++i) {
            if (input[i] == '\\' && i + 1 < input.size()) {
                const char next = input[++i];
                value += next == 'n' ? '\n' : next == 'r' ? '\r' : next == 't' ? '\t' : next;
            } else {
                value += input[i];
            }
        }
        decoder.transform(value, nullptr);
        std::cout << input << '\t';
        for (unsigned char c : value) {
            constexpr char hex[] = "0123456789abcdef";
            std::cout << hex[c >> 4] << hex[c & 15];
        }
        std::cout << '\n';
    }
}

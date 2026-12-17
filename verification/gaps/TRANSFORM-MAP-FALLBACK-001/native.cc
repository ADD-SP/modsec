#include <iomanip>
#include <iostream>
#include <string>
#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include "src/actions/transformations/url_decode_uni.h"

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    modsecurity::ModSecurity engine;
    std::cerr << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const std::string config = std::string("SecUnicodeMapFile ") + argv[1] + " 1252\n";
    if (rules.load(config.c_str()) < 0) {
        std::cerr << rules.m_parserError.str();
        return 3;
    }
    modsecurity::Transaction tx(&engine, &rules, nullptr);
    modsecurity::actions::transformations::UrlDecodeUni conversion("urlDecodeUni");
    const std::string inputs[] = {
        "%u2363", "%u1242+%uFF34+%u2363", "%uFF41%uFF5A%uFF42%uFF59",
        "%u2363%u1242%u2363", "%u0041%U0062", "Letters", "", "%u006", "%u00G1"
    };
    for (const bool mapped : {true, false}) {
        for (unsigned i = 0; i < sizeof(inputs) / sizeof(inputs[0]); ++i) {
            std::string output = inputs[i];
            conversion.transform(output, mapped ? &tx : nullptr);
            std::cout << (mapped ? "map" : "default") << ':' << i << ':';
            for (unsigned char byte : output) {
                std::cout << std::hex << std::setw(2) << std::setfill('0') << static_cast<unsigned>(byte);
            }
            std::cout << std::dec << '\n';
        }
    }
}

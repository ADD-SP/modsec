// Offline rule-loader probe against the installed public ModSecurity C++ API.
// Input is a sequence of 8-byte big-endian lengths and exact SecLang bytes.
#include <iostream>
#include <cstdint>
#include <string>
#include <cstdio>
#include <fcntl.h>
#include <unistd.h>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"

int main() {
    modsecurity::ModSecurity engine;
    for (;;) {
        unsigned char header[8];
        std::cin.read(reinterpret_cast<char *>(header), sizeof(header));
        if (std::cin.gcount() == 0) break;
        if (std::cin.gcount() != sizeof(header)) return 2;
        std::uint64_t length = 0;
        for (unsigned char byte : header) length = (length << 8) | byte;
        if (length > 16 * 1024 * 1024) return 2;
        std::string rules(static_cast<std::size_t>(length), '\0');
        std::cin.read(rules.data(), static_cast<std::streamsize>(length));
        if (static_cast<std::uint64_t>(std::cin.gcount()) != length) return 2;
        modsecurity::RulesSet config;
        std::fflush(stdout);
        const int saved_stdout = dup(STDOUT_FILENO);
        const int quiet = open("/dev/null", O_WRONLY);
        if (saved_stdout < 0 || quiet < 0 || dup2(quiet, STDOUT_FILENO) < 0) return 2;
        const int errors = config.load(rules.c_str());
        std::fflush(stdout);
        if (dup2(saved_stdout, STDOUT_FILENO) < 0) return 2;
        close(saved_stdout);
        close(quiet);
        std::cout << (errors >= 0 ? "ACCEPT" : "REJECT") << '\n';
    }
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>

#include <fstream>
#include <iostream>
#include <string>

namespace {
std::string json(const std::string& value) {
    std::string out = "\"";
    for (unsigned char ch : value) {
        switch (ch) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (ch < 0x20) out += "?";
                else out += static_cast<char>(ch);
        }
    }
    return out + "\"";
}

bool run_case(const std::string& id, const std::string& path,
              modsecurity::ModSecurity& engine) {
    modsecurity::RulesSet rules;
    const int load_result = rules.loadFromUri(path.c_str());
    const std::string parser_error = rules.getParserError();
    std::cout << "{\"case_id\":" << json(id)
              << ",\"rules_path\":" << json(path)
              << ",\"load_result\":" << load_result
              << ",\"parser_error\":" << json(parser_error);
    if (load_result < 0) {
        std::cout << ",\"transaction\":null}\n";
        return true;
    }

    modsecurity::Transaction tx(&engine, &rules, id.c_str(), nullptr);
    const int connection = tx.processConnection("127.0.0.1", 12345,
                                                 "127.0.0.1", 8080);
    const int uri = tx.processURI("/capture?item=benign", "GET", "HTTP/1.1");
    const int request_headers = tx.addRequestHeader("Host", "localhost");
    const int request_headers_phase = tx.processRequestHeaders();
    const int request_body = tx.processRequestBody();
    const int response_headers = tx.processResponseHeaders(200, "HTTP/1.1");
    const int response_body = tx.processResponseBody();
    const int logging = tx.processLogging();
    std::cout << ",\"transaction\":{\"phase_returns\":{"
              << "\"connection\":" << connection << ",\"uri\":" << uri
              << ",\"add_request_header\":" << request_headers
              << ",\"request_headers\":" << request_headers_phase
              << ",\"request_body\":" << request_body
              << ",\"response_headers\":" << response_headers
              << ",\"response_body\":" << response_body
              << ",\"logging\":" << logging << "}}}\n";
    return true;
}
}  // namespace

int main(int argc, char** argv) {
    if (argc != 2) {
        std::cerr << "usage: reference-capture MANIFEST.tsv\n";
        return 2;
    }
    modsecurity::ModSecurity engine;
    const std::string version = engine.whoAmI();
    if (version.find("3.0.17") == std::string::npos) {
        std::cerr << "expected ModSecurity 3.0.17, got: " << version << '\n';
        return 2;
    }
    std::ifstream manifest(argv[1]);
    if (!manifest) {
        std::cerr << "cannot open manifest: " << argv[1] << '\n';
        return 2;
    }
    std::string line;
    size_t line_number = 0;
    while (std::getline(manifest, line)) {
        ++line_number;
        if (line.empty() || line[0] == '#') continue;
        const auto tab = line.find('\t');
        if (tab == std::string::npos || tab == 0 || tab + 1 == line.size() ||
            line.find('\t', tab + 1) != std::string::npos) {
            std::cerr << "invalid manifest row " << line_number
                      << ": expected case_id<TAB>rules_path\n";
            return 2;
        }
        run_case(line.substr(0, tab), line.substr(tab + 1), engine);
    }
    return manifest.bad() ? 2 : 0;
}

#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <modsecurity/intervention.h>
#include <yajl/yajl_tree.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <fstream>
#include <memory>
#include <string>
#include <vector>

namespace {
struct Events { std::vector<std::string> logs; };
void log_callback(void *data, const void *message) {
    auto *events = static_cast<Events *>(data);
    if (message != nullptr) events->logs.emplace_back(static_cast<const char *>(message));
}
std::string string_value(const yajl_val v, const char *fallback) {
    if (v == nullptr || !YAJL_IS_STRING(v)) return fallback;
    return std::string(YAJL_GET_STRING(v));
}
void json_string(const std::string &s) {
    std::cout << '"';
    for (unsigned char c : s) {
        if (c == '"' || c == '\\') std::cout << '\\' << c;
        else if (c < 0x20) std::cout << "\\u00" << "0123456789abcdef"[c >> 4] << "0123456789abcdef"[c & 15];
        else std::cout << static_cast<char>(c);
    }
    std::cout << '"';
}
std::string bytes(yajl_val v) {
    if (YAJL_IS_STRING(v)) return std::string(YAJL_GET_STRING(v));
    if (YAJL_IS_ARRAY(v)) {
        std::string out;
        for (size_t i = 0; i < YAJL_GET_ARRAY(v)->len; ++i) {
            yajl_val n = YAJL_GET_ARRAY(v)->values[i];
            if (!YAJL_IS_INTEGER(n) || YAJL_GET_INTEGER(n) < 0 || YAJL_GET_INTEGER(n) > 255) throw std::runtime_error("byte array contains a non-u8 value");
            out.push_back(static_cast<char>(YAJL_GET_INTEGER(n)));
        }
        return out;
    }
    throw std::runtime_error("expected UTF-8 string or byte array");
}
std::string field(yajl_val object, const char *key, const char *fallback) {
    const char *path[] = {key, nullptr};
    return string_value(yajl_tree_get(object, path, yajl_t_string), fallback);
}
}

int main(int argc, char **argv) {
    if (argc != 2) { std::cerr << "usage: reference-observer <trusted-config-file>\n"; return 2; }
    std::ifstream config(argv[1], std::ios::binary);
    if (!config) { std::cerr << "cannot read trusted config file\n"; return 2; }
    const std::string trusted_rules((std::istreambuf_iterator<char>(config)), {});
    if (trusted_rules.find('\0') != std::string::npos) { std::cerr << "trusted config contains NUL\n"; return 2; }
    std::string line;
    while (std::getline(std::cin, line)) {
        yajl_val root = nullptr;
        char error[1024]{};
        root = yajl_tree_parse(line.c_str(), error, sizeof(error));
        try {
            if (!root || !YAJL_IS_OBJECT(root)) throw std::runtime_error(root ? "case must be an object" : error);
            const char *rules_path[] = {"rules", nullptr};
            yajl_val rules_node = yajl_tree_get(root, rules_path, yajl_t_any);
            if (rules_node && bytes(rules_node) != trusted_rules) {
                std::cout << "{\"v\":1,\"id\":"; json_string(field(root, "id", ""));
                std::cout << ",\"raw_line\":"; json_string(line);
                std::cout << ",\"error\":\"unsupported_config: incoming rules differ from trusted CLI config\",\"transactions\":[]}\n";
                yajl_tree_free(root); continue;
            }
            modsecurity::ModSecurity engine;
            engine.setServerLogCb(log_callback);
            modsecurity::RulesSet rules;
            const int load_result = rules.load(trusted_rules.c_str());
            if (load_result < 0) throw std::runtime_error("reference rejected rules input");
            const char *transactions_path[] = {"transactions", nullptr};
            yajl_val txs = yajl_tree_get(root, transactions_path, yajl_t_array);
            if (txs == nullptr) throw std::runtime_error("transactions must be an array");
            std::cout << "{\"v\":1,\"id\":";
            json_string(field(root, "id", ""));
            std::cout << ",\"raw_line\":"; json_string(line);
            std::cout << ",\"engine_version\":\"" << MODSECURITY_VERSION << "\",\"transactions\":[";
            for (size_t ti = 0; ti < YAJL_GET_ARRAY(txs)->len; ++ti) {
                if (ti) std::cout << ',';
                Events events;
                modsecurity::Transaction tx(&engine, &rules, nullptr);
                yajl_val in = YAJL_GET_ARRAY(txs)->values[ti];
                auto get = [&](const char *k, const char *d) { return field(in, k, d); };
                const std::string client = get("client_ip", "127.0.0.1"), server = get("server_ip", "127.0.0.1");
                const std::string method = get("method", "GET"), uri = get("uri", "/");
                const std::string version = get("version", "1.1"), protocol = get("protocol", "HTTP/1.1");
                (void)tx.processConnection(client.c_str(), 12345, server.c_str(), 80);
                (void)tx.processURI(uri.c_str(), method.c_str(), version.c_str());
                (void)tx.processRequestHeaders();
                (void)tx.processRequestBody();
                (void)tx.processResponseHeaders(200, protocol);
                (void)tx.processResponseBody();
                modsecurity::ModSecurityIntervention intervention{};
                modsecurity::intervention::reset(&intervention);
                const bool interrupted = tx.intervention(&intervention);
                (void)tx.processLogging();
                std::cout << "{\"index\":" << ti << ",\"lifecycle\":[\"connection\",\"uri\",\"request_headers\",\"request_body\",\"response_headers\",\"response_body\",\"logging\"],\"intervention\":{\"present\":" << (interrupted ? "true" : "false") << ",\"status\":" << intervention.status << ",\"disruptive\":" << (intervention.disruptive ? "true" : "false") << "},\"logs\":[";
                for (size_t i = 0; i < events.logs.size(); ++i) { if (i) std::cout << ','; json_string(events.logs[i]); }
                std::cout << "]}";
                modsecurity::intervention::clean(&intervention);
            }
            std::cout << "]}\n";
        } catch (const std::exception &e) {
            std::cout << "{\"v\":1,\"error\":"; json_string(e.what()); std::cout << "}\n";
        }
        if (root) yajl_tree_free(root);
    }
}

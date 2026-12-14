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
#include <sstream>
#include <string>
#include <vector>

namespace {
struct Events { std::vector<std::string> logs; };
struct InterventionRecord { std::string phase; int status; bool disruptive; };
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
std::string required_field(yajl_val object, const char *key) {
    const char *path[] = {key, nullptr};
    yajl_val value = yajl_tree_get(object, path, yajl_t_any);
    if (value == nullptr) throw std::runtime_error(std::string("missing transaction field: ") + key);
    return bytes(value);
}
void add_headers(modsecurity::Transaction& tx, yajl_val input, const char *key, bool response) {
    const char *path[] = {key, nullptr};
    yajl_val headers = yajl_tree_get(input, path, yajl_t_array);
    if (!headers) throw std::runtime_error(std::string(key) + " must be an array of byte pairs");
    auto* array = YAJL_GET_ARRAY(headers);
    for (size_t i = 0; i < array->len; ++i) {
        yajl_val pair = array->values[i];
        if (!YAJL_IS_ARRAY(pair) || YAJL_GET_ARRAY(pair)->len != 2)
            throw std::runtime_error(std::string(key) + " entries must be pairs");
        auto* values = YAJL_GET_ARRAY(pair);
        std::string name = bytes(values->values[0]), value = bytes(values->values[1]);
        int rc = response ? tx.addResponseHeader(reinterpret_cast<const unsigned char*>(name.data()), name.size(), reinterpret_cast<const unsigned char*>(value.data()), value.size())
                          : tx.addRequestHeader(reinterpret_cast<const unsigned char*>(name.data()), name.size(), reinterpret_cast<const unsigned char*>(value.data()), value.size());
        if (rc < 0) throw std::runtime_error(std::string("reference rejected ") + key);
    }
}
std::string body_bytes(yajl_val input, const char *key) {
    const char *path[] = {key, nullptr};
    yajl_val value = yajl_tree_get(input, path, yajl_t_any);
    if (!YAJL_IS_ARRAY(value)) throw std::runtime_error(std::string(key) + " must be an array of byte arrays");
    std::string result;
    auto* segments = YAJL_GET_ARRAY(value);
    for (size_t i = 0; i < segments->len; ++i) result += bytes(segments->values[i]);
    return result;
}
int integer_field(yajl_val object, const char *key, int fallback, int minimum, int maximum) {
    const char *path[] = {key, nullptr};
    yajl_val value = yajl_tree_get(object, path, yajl_t_any);
    if (!value) return fallback;
    if (!YAJL_IS_INTEGER(value) || YAJL_GET_INTEGER(value) < minimum || YAJL_GET_INTEGER(value) > maximum)
        throw std::runtime_error(std::string("invalid integer transaction field: ") + key);
    return static_cast<int>(YAJL_GET_INTEGER(value));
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
        std::ostringstream buffered_output;
        std::streambuf *const stdout_buffer = std::cout.rdbuf(buffered_output.rdbuf());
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
                std::cout.rdbuf(stdout_buffer);
                std::cout << buffered_output.str();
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
                modsecurity::Transaction tx(&engine, &rules, &events);
                yajl_val in = YAJL_GET_ARRAY(txs)->values[ti];
                if (!YAJL_IS_OBJECT(in)) throw std::runtime_error("transaction must be an object");
                const std::string stage_id = required_field(in, "stage_id");
                const std::string client = required_field(in, "client_ip"), server = required_field(in, "server_ip");
                const std::string method = required_field(in, "method"), uri = required_field(in, "uri");
                const std::string version = required_field(in, "version"), protocol = required_field(in, "protocol");
                const int client_port = integer_field(in, "client_port", 12345, 0, 65535);
                const int server_port = integer_field(in, "server_port", 80, 0, 65535);
                const int status = integer_field(in, "status", 200, 100, 999);
                const std::string request_body = body_bytes(in, "request_body");
                const std::string response_body = body_bytes(in, "response_body");
                auto checked = [](int rc, const char *phase) { if (rc < 0) throw std::runtime_error(std::string("reference failed phase: ") + phase); };
                std::vector<std::string> lifecycle;
                std::vector<InterventionRecord> interventions;
                bool interrupted = false;
                int intervention_status = 0;
                auto phase_intervention = [&](const char *phase) {
                    modsecurity::ModSecurityIntervention observed{};
                    modsecurity::intervention::reset(&observed);
                    const bool present = tx.intervention(&observed);
                    if (present) {
                        interventions.push_back({phase, observed.status, observed.disruptive != 0});
                        intervention_status = observed.status;
                        interrupted = observed.disruptive;
                    }
                    modsecurity::intervention::clean(&observed);
                    return interrupted;
                };
                auto run_phase = [&](const char *name, auto &&operation) {
                    operation();
                    lifecycle.emplace_back(name);
                    return phase_intervention(name);
                };
                run_phase("connection", [&] { checked(tx.processConnection(client.c_str(), client_port, server.c_str(), server_port), "connection"); });
                if (!interrupted) run_phase("uri", [&] { checked(tx.processURI(uri.c_str(), method.c_str(), version.c_str()), "uri"); });
                if (!interrupted) {
                    add_headers(tx, in, "request_headers", false);
                    run_phase("request_headers", [&] { checked(tx.processRequestHeaders(), "request_headers"); });
                }
                if (!interrupted) {
                    if (!request_body.empty()) checked(tx.appendRequestBody(reinterpret_cast<const unsigned char*>(request_body.data()), request_body.size()), "append_request_body");
                    run_phase("request_body", [&] { checked(tx.processRequestBody(), "request_body"); });
                }
                if (!interrupted) {
                    add_headers(tx, in, "response_headers", true);
                    run_phase("response_headers", [&] { checked(tx.processResponseHeaders(status, protocol), "response_headers"); });
                }
                if (!interrupted) {
                    if (!response_body.empty()) checked(tx.appendResponseBody(reinterpret_cast<const unsigned char*>(response_body.data()), response_body.size()), "append_response_body");
                    run_phase("response_body", [&] { checked(tx.processResponseBody(), "response_body"); });
                }
                checked(tx.processLogging(), "logging");
                lifecycle.emplace_back("logging");
                std::cout << "{\"index\":" << ti << ",\"stage_id\":"; json_string(stage_id); std::cout << ",\"lifecycle\":[";
                for (size_t i = 0; i < lifecycle.size(); ++i) { if (i) std::cout << ','; json_string(lifecycle[i]); }
                std::cout << "],\"intervention\":{\"present\":" << (!interventions.empty() ? "true" : "false") << ",\"status\":" << intervention_status << ",\"disruptive\":" << (interrupted ? "true" : "false") << "},\"interventions\":[";
                for (size_t i = 0; i < interventions.size(); ++i) {
                    if (i) std::cout << ',';
                    std::cout << "{\"phase\":"; json_string(interventions[i].phase);
                    std::cout << ",\"status\":" << interventions[i].status << ",\"disruptive\":" << (interventions[i].disruptive ? "true" : "false") << '}';
                }
                std::cout << "],\"logs\":[";
                for (size_t i = 0; i < events.logs.size(); ++i) { if (i) std::cout << ','; json_string(events.logs[i]); }
                std::cout << "]}";
            }
            std::cout << "]}\n";
            std::cout.rdbuf(stdout_buffer);
            std::cout << buffered_output.str();
        } catch (const std::exception &e) {
            std::cout.rdbuf(stdout_buffer);
            std::cout << "{\"v\":1,\"error\":"; json_string(e.what()); std::cout << "}\n";
        }
        if (root) yajl_tree_free(root);
    }
}

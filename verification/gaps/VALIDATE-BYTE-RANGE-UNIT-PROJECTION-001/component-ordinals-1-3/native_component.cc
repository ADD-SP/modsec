// Fixed, offline replay of only the three qualified ordinary component records.
// No rules are loaded or executed. The empty ruleset/transaction are solely
// lifetime-valid RuleMessage context, matching the original UNIT harness.
#include <fstream>
#include <iostream>
#include <iterator>
#include <memory>
#include <string>
#include <yajl/yajl_tree.h>
#include "modsecurity/modsecurity.h"
#include "modsecurity/rules_set.h"
#include "src/operators/operator.h"

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    std::ifstream file(argv[1]);
    const std::string json((std::istreambuf_iterator<char>(file)), {});
    char error[1024]{};
    yajl_val records = yajl_tree_parse(json.c_str(), error, sizeof(error));
    if (!records || !YAJL_IS_ARRAY(records) || records->u.array.len != 3) return 3;
    modsecurity::ModSecurity engine;
    modsecurity::RulesSet rules;
    std::cout << "runtime=" << engine.whoAmI() << '\n';
    for (size_t index = 0; index < 3; ++index) {
        const yajl_val record = records->u.array.values[index];
        const char *param_path[] = {"param", nullptr};
        const char *input_path[] = {"input", nullptr};
        const char *name_path[] = {"name", nullptr};
        const char *ret_path[] = {"ret", nullptr};
        // Original UnitTest::from_yajl_node assigns these C strings. For these
        // three records json2bin has nothing to replace after that assignment.
        const std::string param = YAJL_GET_STRING(yajl_tree_get(record, param_path, yajl_t_string));
        const std::string input = YAJL_GET_STRING(yajl_tree_get(record, input_path, yajl_t_string));
        const std::string name = YAJL_GET_STRING(yajl_tree_get(record, name_path, yajl_t_string));
        const bool expected = YAJL_GET_INTEGER(yajl_tree_get(record, ret_path, yajl_t_number));
        std::unique_ptr<modsecurity::operators::Operator> component(
            modsecurity::operators::Operator::instantiate(name, param));
        if (!component) return 4;
        std::string init_error;
        const bool initialized = component->init("ordinary-component", &init_error);
        modsecurity::Transaction transaction(&engine, &rules, nullptr);
        modsecurity::RuleWithActions rule(nullptr, nullptr, "ordinary-component", -1);
        modsecurity::RuleMessage message(rule, transaction);
        const bool actual = component->evaluate(&transaction, &rule, input, message);
        std::cout << "ordinal=" << index + 1 << " init=" << initialized
                  << " effective_len=" << input.size() << " actual=" << actual
                  << " expected=" << expected << " assertion=" << (actual == expected)
                  << " error=" << init_error << '\n';
    }
    yajl_tree_free(records);
}

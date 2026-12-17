#include <modsecurity/modsecurity.h>
#include <modsecurity/rules_set.h>
#include <modsecurity/transaction.h>
#include <iostream>

// Synthetic, memory-only public API consumer. No filename is opened.
int main() {
    modsecurity::ModSecurity engine;
    std::cout << engine.whoAmI() << '\n';
    modsecurity::RulesSet rules;
    const char *source = "SecRuleEngine On\nSecRequestBodyAccess On\n"
        "SecRule FILES:fruit \"@streq apricot.txt\" \"id:250901,phase:2,pass,log,msg:'fruit metadata'\"\n"
        "SecRule FILES:fruit \"@streq apricot.txt\" \"id:250902,phase:3,pass,log,msg:'later metadata'\"\n";
    if (rules.load(source, "T2509") < 0) return 1;
    // Source-verified defaults must not enable saving/extraction.
    using P = modsecurity::RulesSetProperties;
    if (rules.m_uploadKeepFiles == P::TrueConfigBoolean ||
        rules.m_tmpSaveUploadedFiles == P::TrueConfigBoolean) return 2;
    for (const std::string label : {"plum", ""}) {
        const std::string body = "--fruit\r\nContent-Disposition: form-data; name=\"fruit\"; filename=\"apricot.txt\"\r\nContent-Type: text/plain\r\n\r\n" + label + "\r\n--fruit--\r\n";
        modsecurity::Transaction tx(&engine, &rules, nullptr);
        tx.processURI("/fruit", "POST", "1.1");
        tx.addRequestHeader("Content-Type", "multipart/form-data; boundary=fruit");
        std::cout << "label=" << label << " headers=" << tx.processRequestHeaders();
        tx.appendRequestBody(reinterpret_cast<const unsigned char *>(body.data()), body.size());
        std::cout << " body=" << tx.processRequestBody();
        tx.addResponseHeader("Content-Type", "text/plain");
        std::cout << " response=" << tx.processResponseHeaders(200, "HTTP/1.1");
        for (auto key : {"fruit", "missing"}) {
            auto value = tx.m_variableFiles.resolveFirst(key);
            std::cout << " FILES:" << key << "=[" << (value ? *value : "") << "]";
        }
        auto name = tx.m_variableFilesNames.resolveFirst("fruit");
        auto size = tx.m_variableFilesSizes.resolveFirst("fruit");
        std::cout << " FILES_NAMES=[" << (name ? *name : "") << "] FILES_SIZES=["
                  << (size ? *size : "") << "] messages=" << tx.m_rulesMessages.size()
                  << " temporary_files=" << tx.m_multipartPartTmpFiles.size() << '\n';
        if (!tx.m_multipartPartTmpFiles.empty()) return 3;
    }
}

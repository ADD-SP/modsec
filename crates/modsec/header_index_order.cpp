#include <cstddef>
#include <exception>
#include <string>
#include <unordered_map>
#include <vector>

namespace {

constexpr unsigned char ascii_lower(unsigned char byte) {
    return byte >= 'A' && byte <= 'Z' ? static_cast<unsigned char>(byte + ('a' - 'A')) : byte;
}

struct HeaderHash {
    std::size_t operator()(const std::string& value) const {
        std::size_t hash = 0;
        for (unsigned char byte : value) {
            hash += ascii_lower(byte);
        }
        return hash;
    }
};

struct HeaderEqual {
    bool operator()(const std::string& left, const std::string& right) const {
        if (left.size() != right.size()) {
            return false;
        }
        for (std::size_t i = 0; i < left.size(); ++i) {
            if (ascii_lower(static_cast<unsigned char>(left[i])) !=
                ascii_lower(static_cast<unsigned char>(right[i]))) {
                return false;
            }
        }
        return true;
    }
};

}  // namespace

// Physical-index projection of ModSecurity's anchored multimap semantics.
// This helper links only the host C++ standard library, never libmodsecurity.
extern "C" int modsec_header_indices(const unsigned char* const* names,
                                     const std::size_t* lengths,
                                     std::size_t count,
                                     std::size_t* output) noexcept {
    try {
        std::unordered_multimap<std::string, std::size_t, HeaderHash, HeaderEqual>
            index;
        index.reserve(10);
        for (std::size_t i = 0; i < count; ++i) {
            index.emplace(std::string(reinterpret_cast<const char*>(names[i]), lengths[i]), i);
        }

        std::vector<std::size_t> order;
        order.reserve(count);
        for (const auto& entry : index) {
            order.insert(order.begin(), entry.second);
        }
        for (std::size_t i = 0; i < count; ++i) {
            output[i] = order[i];
        }
        return 1;
    } catch (const std::exception&) {
        return 0;
    } catch (...) {
        return 0;
    }
}

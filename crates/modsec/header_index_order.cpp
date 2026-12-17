#include <cstddef>
#include <exception>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>
#include "header_index_order.h"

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

// Physical-index projection of the anchored multimap's observed iteration semantics.
// This helper links only the host C++ standard library, never libmodsecurity.
rust::Vec<std::size_t> header_indices(rust::Slice<const std::uint8_t> bytes,
                                      rust::Slice<const std::size_t> offsets) {
    if (offsets.empty() || offsets.front() != 0 || offsets.back() != bytes.size()) {
        throw std::invalid_argument("invalid header byte offsets");
    }
    for (std::size_t i = 1; i < offsets.size(); ++i) {
        if (offsets[i] < offsets[i - 1] || offsets[i] > bytes.size()) {
            throw std::invalid_argument("invalid header byte offsets");
        }
    }
    try {
        std::unordered_multimap<std::string, std::size_t, HeaderHash, HeaderEqual>
            index;
        index.reserve(10);
        const std::size_t count = offsets.size() - 1;
        for (std::size_t i = 0; i < count; ++i) {
            const auto length = offsets[i + 1] - offsets[i];
            const auto* data = length == 0
                                   ? ""
                                   : reinterpret_cast<const char*>(bytes.data() + offsets[i]);
            index.emplace(std::string(data, length), i);
        }

        std::vector<std::size_t> order;
        order.reserve(count);
        for (const auto& entry : index) {
            order.insert(order.begin(), entry.second);
        }
        rust::Vec<std::size_t> result;
        result.reserve(order.size());
        for (const auto index : order) {
            result.push_back(index);
        }
        return result;
    } catch (const std::exception& error) {
        throw std::runtime_error(error.what());
    } catch (...) {
        throw std::runtime_error("unknown header index failure");
    }
}

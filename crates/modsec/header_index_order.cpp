#include <cstddef>
#include <exception>
#include <string>
#include <unordered_map>
#include "header_index_order.h"
#include "modsec/src/header_bridge.rs.h"

namespace {

constexpr unsigned char ascii_lower(unsigned char byte) {
    return byte >= 'A' && byte <= 'Z' ? static_cast<unsigned char>(byte + ('a' - 'A')) : byte;
}

struct HeaderHash {
    std::size_t operator()(const std::string& value) const {
        std::size_t hash = 0;
        for (unsigned char byte : value) hash += ascii_lower(byte);
        return hash;
    }
};

struct HeaderEqual {
    bool operator()(const std::string& left, const std::string& right) const {
        if (left.size() != right.size()) return false;
        for (std::size_t i = 0; i < left.size(); ++i) {
            if (ascii_lower(static_cast<unsigned char>(left[i])) !=
                ascii_lower(static_cast<unsigned char>(right[i]))) return false;
        }
        return true;
    }
};

}  // namespace

// SAFETY: CXX supplies valid borrowed slices and owned Vec storage. This
// noexcept function retains no borrowed input, writes only within the supplied
// initialized vector, and converts catchable C++ exceptions to Unavailable.
HeaderOrder header_indices(rust::Slice<const std::uint8_t> bytes,
                           rust::Slice<const std::size_t> offsets,
                           rust::Vec<std::size_t> indices) noexcept {
    HeaderOrder result{HeaderOrderStatus::Unavailable, std::move(indices)};
    try {
        if (offsets.empty() || offsets.front() != 0 || offsets.back() != bytes.size()) return result;
        for (std::size_t i = 1; i < offsets.size(); ++i) {
            if (offsets[i] < offsets[i - 1] || offsets[i] > bytes.size()) return result;
        }
        const std::size_t count = offsets.size() - 1;
        if (result.indices.size() != count) return result;
        std::unordered_multimap<std::string, std::size_t, HeaderHash, HeaderEqual> index;
        index.reserve(10);
        for (std::size_t i = 0; i < count; ++i) {
            const auto length = offsets[i + 1] - offsets[i];
            const auto* data = length == 0 ? "" : reinterpret_cast<const char*>(bytes.data() + offsets[i]);
            index.emplace(std::string(data, length), i);
        }
        std::size_t position = count;
        for (const auto& entry : index) result.indices[--position] = entry.second;
        result.status = HeaderOrderStatus::Ready;
    } catch (...) {
        // Preserve only the typed unavailable outcome; do not allocate or
        // transport exception text across the CXX boundary.
    }
    return result;
}

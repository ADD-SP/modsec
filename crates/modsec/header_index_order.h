#pragma once

#include "rust/cxx.h"
#include <cstddef>

struct HeaderOrder;

// Borrowed byte/offset inputs are used only synchronously; output storage is
// transferred in already initialized from Rust and returned by value.
HeaderOrder header_indices(rust::Slice<const std::uint8_t> bytes,
                           rust::Slice<const std::size_t> offsets,
                           rust::Vec<std::size_t> indices) noexcept;

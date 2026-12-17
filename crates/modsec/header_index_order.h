#pragma once

#include "rust/cxx.h"
#include <cstddef>
#include <vector>

rust::Vec<std::size_t> header_indices(rust::Slice<const std::uint8_t> bytes,
                                      rust::Slice<const std::size_t> offsets);

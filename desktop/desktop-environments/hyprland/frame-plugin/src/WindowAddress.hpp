// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <cstdint>
#include <optional>
#include <string_view>

namespace Frame {
    std::optional<std::uintptr_t> parseWindowAddress(std::string_view text);
}

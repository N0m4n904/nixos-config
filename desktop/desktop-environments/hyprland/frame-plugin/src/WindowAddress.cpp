// SPDX-License-Identifier: GPL-3.0-only
#include "WindowAddress.hpp"

#include <charconv>

namespace Frame {
    std::optional<std::uintptr_t> parseWindowAddress(std::string_view text) {
        constexpr std::string_view PREFIX = "0x";
        if (!text.starts_with(PREFIX))
            return std::nullopt;

        const auto     DIGITS  = text.substr(PREFIX.size());
        const auto*    END     = DIGITS.data() + DIGITS.size();
        std::uintptr_t address = 0;
        const auto [parsedUntil, error] = std::from_chars(DIGITS.data(), END, address, 16);
        if (DIGITS.empty() || error != std::errc{} || parsedUntil != END)
            return std::nullopt;

        return address;
    }
}

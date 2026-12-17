// SPDX-License-Identifier: GPL-3.0-only
#include "../src/WindowAddress.hpp"

#include <cstdlib>
#include <print>
#include <string_view>

namespace {
    bool expect(bool holds, std::string_view fact) {
        if (!holds)
            std::println(stderr, "failed: {}", fact);
        return holds;
    }
}

int main() {
    using Frame::parseWindowAddress;

    const bool ALL_HOLD = expect(parseWindowAddress("0x5d9cc9cf1200") == 0x5d9cc9cf1200, "an address with 0x reads as its hexadecimal value") &&
        expect(!parseWindowAddress("5d9cc9cf1200"), "an address without 0x is refused") &&
        expect(!parseWindowAddress("0x"), "0x without digits is refused") &&
        expect(!parseWindowAddress("0x5d9cc9cf1200 "), "trailing text is refused") &&
        expect(!parseWindowAddress("Terminal — ~/Documents"), "an ordinary title is refused");

    return ALL_HOLD ? EXIT_SUCCESS : EXIT_FAILURE;
}

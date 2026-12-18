// SPDX-License-Identifier: GPL-3.0-only
#include "../src/BarOpening.hpp"
#include "FrameGeometry.hpp"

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
    using namespace Frame;

    const bool ALL_HOLD = expect(barOpeningWithRoom(BAR_HEIGHT) == eBarOpening::UPWARD, "a bar opens upward where it fits exactly") &&
        expect(barOpeningWithRoom(BAR_HEIGHT + 100) == eBarOpening::UPWARD, "a bar opens upward with room to spare") &&
        expect(barOpeningWithRoom(BAR_HEIGHT - 0.5) == eBarOpening::DOWNWARD, "a bar opens downward where it would lack half a pixel") &&
        expect(barOpeningWithRoom(LENS_HEIGHT) == eBarOpening::DOWNWARD, "a lens at the top of the free area opens downward") &&
        expect(barOpeningName(eBarOpening::UPWARD) == "up", "an upward bar is named up") &&
        expect(barOpeningName(eBarOpening::DOWNWARD) == "down", "a downward bar is named down");

    return ALL_HOLD ? EXIT_SUCCESS : EXIT_FAILURE;
}

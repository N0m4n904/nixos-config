// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <cstdint>
#include <string_view>

namespace Frame {
    enum class eBarOpening : uint8_t {
        UPWARD,
        DOWNWARD,
    };

    eBarOpening      barOpeningWithRoom(double roomAboveLensBottom);
    std::string_view barOpeningName(eBarOpening opening);
}

// SPDX-License-Identifier: GPL-3.0-only
#include "BarOpening.hpp"

#include "FrameGeometry.hpp"

#include <utility>

namespace Frame {
    eBarOpening barOpeningWithRoom(double roomAboveLensBottom) {
        return roomAboveLensBottom >= BAR_HEIGHT ? eBarOpening::UPWARD : eBarOpening::DOWNWARD;
    }

    std::string_view barOpeningName(eBarOpening opening) {
        switch (opening) {
            case eBarOpening::UPWARD: return "up";
            case eBarOpening::DOWNWARD: return "down";
        }
        std::unreachable();
    }
}

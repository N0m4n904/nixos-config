// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "SnapGeometry.hpp"

#include <cstdint>
#include <optional>
#include <string_view>

namespace Frame {
    enum class ePlacement : uint8_t {
        FREE,
        MAXIMIZED,
        SNAPPED_LEFT,
        SNAPPED_RIGHT,
    };

    std::string_view         placementName(ePlacement placement);
    ePlacement               placementAtEdge(eSnapSide edge);
    std::optional<eSnapSide> snapSideOf(ePlacement placement);
}

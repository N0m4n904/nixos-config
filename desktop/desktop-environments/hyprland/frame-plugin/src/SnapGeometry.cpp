// SPDX-License-Identifier: GPL-3.0-only
#include "SnapGeometry.hpp"

#include <cmath>
#include <utility>

using Hyprutils::Math::CBox;
using Hyprutils::Math::Vector2D;

namespace Frame {
    namespace {
        // Product choice: the pointer snaps within 16 logical pixels of a monitor edge.
        constexpr double SNAP_BAND = 16;
    }

    std::optional<eSnapSide> snapSideAt(const CBox& monitor, const Vector2D& pointer) {
        if (pointer.x - monitor.x < SNAP_BAND)
            return eSnapSide::LEFT;
        if (monitor.x + monitor.w - pointer.x <= SNAP_BAND)
            return eSnapSide::RIGHT;
        if (pointer.y - monitor.y < SNAP_BAND)
            return eSnapSide::TOP;
        return std::nullopt;
    }

    CBox snappedArea(const CBox& workArea, eSnapSide side) {
        const auto HALF = std::floor(workArea.w / 2);
        switch (side) {
            case eSnapSide::LEFT: return {workArea.x, workArea.y, HALF, workArea.h};
            case eSnapSide::RIGHT: return {workArea.x + HALF, workArea.y, workArea.w - HALF, workArea.h};
            case eSnapSide::TOP: return workArea;
        }
        std::unreachable();
    }

    CBox restoredUnderPointer(const CBox& snapped, const Vector2D& restoredSize, const Vector2D& pointer) {
        const auto GRIP = ((pointer - snapped.pos()) / snapped.size()).clamp({0, 0}, {1, 1});
        return {pointer - GRIP * restoredSize, restoredSize};
    }
}

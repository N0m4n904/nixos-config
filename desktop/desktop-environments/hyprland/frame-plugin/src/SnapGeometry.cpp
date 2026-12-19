// SPDX-License-Identifier: GPL-3.0-only
#include "SnapGeometry.hpp"

#include <algorithm>
#include <cmath>
#include <utility>

using Hyprutils::Math::CBox;
using Hyprutils::Math::Vector2D;

namespace Frame {
    namespace {
        // Product choice: the pointer snaps within 16 logical pixels of a monitor edge.
        constexpr double SNAP_BAND = 16;

        double leftHalfWidth(double workAreaWidth, double leftMinWidth, double rightMinWidth) {
            return std::max(leftMinWidth, std::min(std::floor(workAreaWidth / 2), workAreaWidth - rightMinWidth));
        }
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

    std::optional<eSnapSide> oppositeHalf(eSnapSide side) {
        switch (side) {
            case eSnapSide::LEFT: return eSnapSide::RIGHT;
            case eSnapSide::RIGHT: return eSnapSide::LEFT;
            case eSnapSide::TOP: return std::nullopt;
        }
        std::unreachable();
    }

    CBox snappedArea(const CBox& workArea, eSnapSide side, SSnapMinWidths minWidths) {
        switch (side) {
            case eSnapSide::LEFT: return {workArea.x, workArea.y, leftHalfWidth(workArea.w, minWidths.own, minWidths.opposite), workArea.h};
            case eSnapSide::RIGHT: {
                const auto WIDTH = std::max(minWidths.own, workArea.w - leftHalfWidth(workArea.w, minWidths.opposite, minWidths.own));
                return {workArea.x + workArea.w - WIDTH, workArea.y, WIDTH, workArea.h};
            }
            case eSnapSide::TOP: return workArea;
        }
        std::unreachable();
    }

    CBox restoredUnderPointer(const CBox& snapped, const Vector2D& restoredSize, const Vector2D& pointer) {
        const auto GRIP = ((pointer - snapped.pos()) / snapped.size()).clamp({0, 0}, {1, 1});
        return {pointer - GRIP * restoredSize, restoredSize};
    }
}

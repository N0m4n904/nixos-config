// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <hyprutils/math/Box.hpp>

#include <cstdint>
#include <optional>

namespace Frame {
    enum class eSnapSide : uint8_t {
        LEFT,
        RIGHT,
        TOP,
    };

    std::optional<eSnapSide> snapSideAt(const Hyprutils::Math::CBox& monitor, const Hyprutils::Math::Vector2D& pointer);
    Hyprutils::Math::CBox    snappedArea(const Hyprutils::Math::CBox& workArea, eSnapSide side);
    Hyprutils::Math::CBox    restoredUnderPointer(const Hyprutils::Math::CBox& snapped, const Hyprutils::Math::Vector2D& restoredSize, const Hyprutils::Math::Vector2D& pointer);
}

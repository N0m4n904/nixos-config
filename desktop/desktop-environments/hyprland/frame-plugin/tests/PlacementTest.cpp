// SPDX-License-Identifier: GPL-3.0-only
#include "../src/Placement.hpp"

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

    const bool ALL_HOLD = expect(placementAtEdge(eSnapSide::TOP) == ePlacement::MAXIMIZED, "the top edge maximizes") &&
        expect(placementAtEdge(eSnapSide::LEFT) == ePlacement::SNAPPED_LEFT, "the left edge snaps left") &&
        expect(placementAtEdge(eSnapSide::RIGHT) == ePlacement::SNAPPED_RIGHT, "the right edge snaps right") &&
        expect(snapSideOf(ePlacement::MAXIMIZED) == eSnapSide::TOP, "a maximized window fills the area of the top edge") &&
        expect(snapSideOf(ePlacement::SNAPPED_LEFT) == eSnapSide::LEFT, "a window snapped left fills the left half") &&
        expect(snapSideOf(ePlacement::SNAPPED_RIGHT) == eSnapSide::RIGHT, "a window snapped right fills the right half") &&
        expect(!snapSideOf(ePlacement::FREE), "a free window fills no area") && expect(placementName(ePlacement::FREE) == "free", "a free window is reported as free") &&
        expect(placementName(ePlacement::MAXIMIZED) == "maximized", "a maximized window is reported as maximized") &&
        expect(placementName(ePlacement::SNAPPED_LEFT) == "left", "a window snapped left is reported as left") &&
        expect(placementName(ePlacement::SNAPPED_RIGHT) == "right", "a window snapped right is reported as right");

    return ALL_HOLD ? EXIT_SUCCESS : EXIT_FAILURE;
}

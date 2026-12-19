// SPDX-License-Identifier: GPL-3.0-only
#include "../src/SnapGeometry.hpp"

#include <cstdlib>
#include <print>
#include <string_view>

using Hyprutils::Math::CBox;
using Hyprutils::Math::Vector2D;

namespace {
    bool expect(bool holds, std::string_view fact) {
        if (!holds)
            std::println(stderr, "failed: {}", fact);
        return holds;
    }
}

int main() {
    using namespace Frame;

    const CBox MONITOR{1920, 0, 3440, 1440};
    const CBox WORK_AREA{1930, 50, 3421, 1380};
    const CBox SMALL{0, 180, 1920, 1080};

    constexpr SSnapMinWidths NO_MIN{.own = 0, .opposite = 0};

    const bool ALL_HOLD = expect(snapSideAt(MONITOR, {1920.0, 700.0}) == eSnapSide::LEFT, "the first pixel column snaps left") &&
        expect(snapSideAt(MONITOR, {1935.5, 700.0}) == eSnapSide::LEFT, "the sixteenth pixel column snaps left") &&
        expect(!snapSideAt(MONITOR, {1936.0, 700.0}), "the seventeenth pixel column snaps nowhere") &&
        expect(snapSideAt(MONITOR, {5359.5, 700.0}) == eSnapSide::RIGHT, "the last pixel column snaps right") &&
        expect(snapSideAt(MONITOR, {5344.0, 700.0}) == eSnapSide::RIGHT, "the sixteenth pixel column from the right snaps right") &&
        expect(!snapSideAt(MONITOR, {5343.5, 700.0}), "the seventeenth pixel column from the right snaps nowhere") &&
        expect(snapSideAt(MONITOR, {3000.0, 15.5}) == eSnapSide::TOP, "the sixteenth pixel row snaps to the top") &&
        expect(!snapSideAt(MONITOR, {3000.0, 16.0}), "the seventeenth pixel row snaps nowhere") &&
        expect(snapSideAt(MONITOR, {1925.0, 5.0}) == eSnapSide::LEFT, "a top corner snaps to its side") &&
        expect(snappedArea(WORK_AREA, eSnapSide::LEFT, NO_MIN) == CBox{1930, 50, 1710, 1380}, "the left half takes the whole pixels below half the width") &&
        expect(snappedArea(WORK_AREA, eSnapSide::RIGHT, NO_MIN) == CBox{3640, 50, 1711, 1380}, "the right half takes the rest of the width") &&
        expect(snappedArea(WORK_AREA, eSnapSide::TOP, NO_MIN) == WORK_AREA, "the top takes the whole work area") &&
        expect(snappedArea(SMALL, eSnapSide::RIGHT, {.own = 972, .opposite = 0}) == CBox{948, 180, 972, 1080}, "a right window wider than the half stays at the right edge") &&
        expect(snappedArea(SMALL, eSnapSide::LEFT, {.own = 972, .opposite = 0}) == CBox{0, 180, 972, 1080}, "a left window wider than the half stays at the left edge") &&
        expect(snappedArea(SMALL, eSnapSide::LEFT, {.own = 300, .opposite = 972}) == CBox{0, 180, 948, 1080}, "a left neighbour gives way to a wide right window") &&
        expect(snappedArea(SMALL, eSnapSide::RIGHT, {.own = 300, .opposite = 972}) == CBox{972, 180, 948, 1080}, "a right neighbour gives way to a wide left window") &&
        expect(snappedArea(SMALL, eSnapSide::LEFT, {.own = 1000, .opposite = 1000}) == CBox{0, 180, 1000, 1080}, "a left window keeps its minimum when both cannot fit") &&
        expect(snappedArea(SMALL, eSnapSide::RIGHT, {.own = 1000, .opposite = 1000}) == CBox{920, 180, 1000, 1080}, "a right window keeps its minimum when both cannot fit") &&
        expect(restoredUnderPointer({0, 50, 1000, 800}, {400.0, 300.0}, {250.0, 250.0}) == CBox{150, 175, 400, 300}, "a restored window keeps the grip point under the pointer") &&
        expect(restoredUnderPointer({0, 50, 1000, 800}, {400.0, 300.0}, {250.0, 40.0}) == CBox{150, 40, 400, 300}, "a grip above the window lands on its top edge");

    return ALL_HOLD ? EXIT_SUCCESS : EXIT_FAILURE;
}

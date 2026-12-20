// SPDX-License-Identifier: GPL-3.0-only
#include "Placement.hpp"

#include <algorithm>
#include <array>
#include <utility>

namespace Frame {
    namespace {
        constexpr std::array<std::pair<ePlacement, std::string_view>, 4> NAMES{{
            {ePlacement::FREE, "free"},
            {ePlacement::MAXIMIZED, "maximized"},
            {ePlacement::SNAPPED_LEFT, "left"},
            {ePlacement::SNAPPED_RIGHT, "right"},
        }};

        constexpr std::array<std::pair<ePlacement, eSnapSide>, 3>        EDGES{{
            {ePlacement::MAXIMIZED, eSnapSide::TOP},
            {ePlacement::SNAPPED_LEFT, eSnapSide::LEFT},
            {ePlacement::SNAPPED_RIGHT, eSnapSide::RIGHT},
        }};
    }

    std::string_view placementName(ePlacement placement) {
        return std::ranges::find(NAMES, placement, &std::pair<ePlacement, std::string_view>::first)->second;
    }

    ePlacement placementAtEdge(eSnapSide edge) {
        return std::ranges::find(EDGES, edge, &std::pair<ePlacement, eSnapSide>::second)->first;
    }

    std::optional<eSnapSide> snapSideOf(ePlacement placement) {
        const auto FOUND = std::ranges::find(EDGES, placement, &std::pair<ePlacement, eSnapSide>::first);
        return FOUND == EDGES.end() ? std::nullopt : std::optional{FOUND->second};
    }
}

// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <hyprland/src/desktop/DesktopTypes.hpp>
#include <hyprland/src/layout/target/Target.hpp>

namespace Layout {
    class CWindowTarget;
}

namespace Frame {
    double             freeAreaTop(const PHLMONITOR& monitor);
    Layout::STargetBox placedBelowTopBar(Layout::CWindowTarget& target, const Layout::STargetBox& box);
    void               placeBelowTopBar(const PHLWINDOW& window);
}

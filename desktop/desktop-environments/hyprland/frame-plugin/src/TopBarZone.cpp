// SPDX-License-Identifier: GPL-3.0-only
#include "TopBarZone.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/layout/target/WindowTarget.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/output/Monitor.hpp>

namespace Frame {
    namespace {
        CBox lowered(const CBox& box, double distance) {
            return box.empty() ? box : CBox{box}.translate({0.0, distance});
        }
    }

    double freeAreaTop(const PHLMONITOR& monitor) {
        return monitor->logicalBox().y + monitor->m_reservedArea.top();
    }

    Layout::STargetBox placedBelowTopBar(Layout::CWindowTarget& target, const Layout::STargetBox& box) {
        const auto WINDOW  = target.window();
        const auto MONITOR = WINDOW ? WINDOW->m_monitor.lock() : nullptr;
        if (!MONITOR || MONITOR->m_reservedArea.top() <= 0 || !target.floating() || Fullscreen::controller()->isFullscreen(WINDOW))
            return box;

        const auto LOWEST_TOP = freeAreaTop(MONITOR) + WINDOW->getWindowExtentsUnified(Desktop::View::RESERVED_EXTENTS).topLeft.y;
        const auto DISTANCE   = LOWEST_TOP - box.logicalBox.y;
        if (DISTANCE <= 0)
            return box;

        return {.logicalBox = lowered(box.logicalBox, DISTANCE), .visualBox = lowered(box.visualBox, DISTANCE)};
    }

    void placeBelowTopBar(const PHLWINDOW& window) {
        if (const auto TARGET = window->layoutTarget())
            TARGET->setPositionGlobal(TARGET->position());
    }
}

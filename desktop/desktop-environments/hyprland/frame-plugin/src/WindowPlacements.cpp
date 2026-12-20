// SPDX-License-Identifier: GPL-3.0-only
#include "WindowPlacements.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/layout/space/Space.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/layout/target/WindowTarget.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/workspace/HLWorkspace.hpp>

#include <algorithm>
#include <ranges>

namespace Frame {
    namespace {
        double minAreaWidth(const PHLWINDOW& window) {
            const auto EXTENTS = window->getWindowExtentsUnified(Desktop::View::RESERVED_EXTENTS);
            return window->minSize().value_or(Vector2D{}).x + EXTENTS.topLeft.x + EXTENTS.bottomRight.x;
        }

        CBox insideDecorations(const PHLWINDOW& window, const CBox& area) {
            return CBox{area}.addExtents(window->getWindowExtentsUnified(Desktop::View::RESERVED_EXTENTS) * -1.0);
        }
    }

    CWindowPlacements::CWindowPlacements() :
        m_closed(Event::bus()->m_events.window.close.listen([this](PHLWINDOW window) { m_placed.erase(PHLWINDOWREF{window}); })),
        m_monitorsArranged(Event::bus()->m_events.monitor.layoutChanged.listen([this] { refit(); })),
        m_layerOpened(Event::bus()->m_events.layer.opened.listen([this](PHLLS) { refit(); })) {}

    ePlacement CWindowPlacements::placementOf(const PHLWINDOW& window) const {
        const auto FOUND = m_placed.find(PHLWINDOWREF{window});
        return FOUND == m_placed.end() ? ePlacement::FREE : FOUND->second.placement;
    }

    void CWindowPlacements::place(const PHLWINDOW& window, ePlacement placement) {
        const auto CURRENT = placementOf(window);
        if (placement == CURRENT)
            return;

        if (placement == ePlacement::FREE) {
            release(window, m_placed.at(PHLWINDOWREF{window}).freeBox);
            return;
        }

        auto& placed = m_placed.try_emplace(PHLWINDOWREF{window}, SPlacedWindow{.placement = placement, .beforeMaximized = CURRENT, .freeBox = window->layoutTarget()->position()})
                           .first->second;
        placed.placement = placement;
        if (placement == ePlacement::MAXIMIZED)
            placed.beforeMaximized = CURRENT;

        reportChange(window);
        refit();
    }

    void CWindowPlacements::setMaximized(const PHLWINDOW& window, bool maximized) {
        if (maximized != (placementOf(window) == ePlacement::MAXIMIZED))
            toggleMaximized(window);
    }

    void CWindowPlacements::toggleMaximized(const PHLWINDOW& window) {
        const auto FOUND         = m_placed.find(PHLWINDOWREF{window});
        const auto WAS_MAXIMIZED = FOUND != m_placed.end() && FOUND->second.placement == ePlacement::MAXIMIZED;
        place(window, WAS_MAXIMIZED ? FOUND->second.beforeMaximized : ePlacement::MAXIMIZED);
    }

    void CWindowPlacements::releaseForDrag(const Layout::Supplementary::CDragStateController& drag) {
        const auto TARGET = drag.target();
        const auto WINDOW = TARGET ? TARGET->window() : nullptr;
        const auto FOUND  = WINDOW && drag.dragThresholdReached() ? m_placed.find(PHLWINDOWREF{WINDOW}) : m_placed.end();
        if (FOUND == m_placed.end())
            return;

        const auto PLACED_BOX = TARGET->position();
        release(WINDOW, drag.mode() == MBIND_MOVE ? restoredUnderPointer(PLACED_BOX, FOUND->second.freeBox.size(), g_pInputManager->getMouseCoordsInternal()) : PLACED_BOX);
    }

    CBox CWindowPlacements::snappedAreaOf(const PHLWINDOW& window, const PHLWORKSPACE& workspace, eSnapSide side) const {
        const auto OPPOSITE         = oppositeHalf(side);
        const auto SNAPPED_OPPOSITE = [&](const auto& entry) {
            const auto OTHER = entry.first.lock();
            return OPPOSITE && validMapped(OTHER) && OTHER != window && OTHER->m_workspace == workspace && snapSideOf(entry.second.placement) == OPPOSITE;
        };
        const auto OPPOSITE_MIN_WIDTH = std::ranges::fold_left(
            m_placed | std::views::filter(SNAPPED_OPPOSITE) | std::views::transform([](const auto& entry) { return minAreaWidth(entry.first.lock()); }), 0.0, std::ranges::max);
        return snappedArea(workspace->space()->workArea(true), side, {.own = minAreaWidth(window), .opposite = OPPOSITE_MIN_WIDTH});
    }

    std::optional<CBox> CWindowPlacements::placedBoxOf(const Layout::ITarget& target) const {
        const auto WINDOW = target.window();
        const auto FOUND  = WINDOW ? m_placed.find(PHLWINDOWREF{WINDOW}) : m_placed.end();
        if (FOUND == m_placed.end() || !WINDOW->m_workspace || Fullscreen::controller()->isFullscreen(WINDOW))
            return std::nullopt;

        return snapSideOf(FOUND->second.placement).transform([&](eSnapSide side) { return insideDecorations(WINDOW, snappedAreaOf(WINDOW, WINDOW->m_workspace, side)); });
    }

    void CWindowPlacements::release(const PHLWINDOW& window, const CBox& freeBox) {
        m_placed.erase(PHLWINDOWREF{window});
        window->layoutTarget()->setPositionGlobal(freeBox);
        reportChange(window);
        refit();
    }

    void CWindowPlacements::refit() {
        std::erase_if(m_placed, [](const auto& entry) { return entry.first.expired(); });
        const auto MAPPED = [](const PHLWINDOW& window) { return validMapped(window); };
        for (const auto& window : m_placed | std::views::keys | std::views::transform(&PHLWINDOWREF::lock) | std::views::filter(MAPPED)) {
            const auto TARGET = window->layoutTarget();
            if (const auto BOX = placedBoxOf(*TARGET); BOX && *BOX != TARGET->position())
                TARGET->setPositionGlobal(*BOX);
        }
    }

    void CWindowPlacements::reportChange(const PHLWINDOW& window) {
        window->backend().setMaximized(placementOf(window) == ePlacement::MAXIMIZED);
        m_changed.emit(window);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
#include "WindowShadows.hpp"

#include <hyprland/src/desktop/rule/windowRule/WindowRuleApplicator.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/render/Renderer.hpp>

namespace Frame {
    namespace {
        // The weakest priority, so that a no_shadow window rule still decides.
        constexpr auto PRIORITY = Desktop::Types::PRIORITY_LAYOUT;
    }

    CWindowShadows::CWindowShadows(CWindowPlacements& placements) :
        m_placements(placements), m_placementChanged(placements.m_changed.listen([this](PHLWINDOW window) { reflect(window); })) {}

    CWindowShadows::~CWindowShadows() {
        for (const auto& window : Desktop::windowState()->windows())
            window->m_ruleApplicator->noShadow().unset(PRIORITY);
    }

    void CWindowShadows::reflect(const PHLWINDOW& window) const {
        auto& noShadow = window->m_ruleApplicator->noShadow();
        if (m_placements.placementOf(window) == ePlacement::FREE)
            noShadow.unset(PRIORITY);
        else
            noShadow.set(true, PRIORITY);
        g_pHyprRenderer->damageWindow(window);
    }
}

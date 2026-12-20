// SPDX-License-Identifier: GPL-3.0-only
#include "PlacementReport.hpp"

#include "PluginHandle.hpp"
#include "WindowListing.hpp"

#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/ipc/s2/S2.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>

#include <format>
#include <ranges>
#include <string>
#include <string_view>

namespace Frame {
    namespace {
        constexpr std::string_view EVENT = "frameplacement";
        constexpr std::string_view QUERY = "frameplacements";

        struct SWindowPlacement {
            std::string      address;
            std::string_view placement;
        };
    }

    CPlacementReport::CPlacementReport(CWindowPlacements& placements) :
        m_placements(placements),
        m_query(HyprlandAPI::registerHyprCtlCommand(g_handle, {.name = std::string{QUERY}, .handler = [this](const auto& request) { return describe(request); }})),
        m_changed(placements.m_changed.listen([this](PHLWINDOW window) { publish(window); })) {}

    CPlacementReport::~CPlacementReport() {
        HyprlandAPI::unregisterHyprCtlCommand(g_handle, m_query);
    }

    void CPlacementReport::publish(const PHLWINDOW& window) const {
        IPC::Socket2::sock()->postEvent({std::string{EVENT}, std::format("{:x},{}", window, placementName(m_placements.placementOf(window)))});
    }

    IPC::Socket1::SResponse CPlacementReport::describe(const IPC::Socket1::SRequest& request) const {
        const auto PLACEMENTS = Desktop::windowState()->windows() | std::views::filter([](const PHLWINDOW& window) { return validMapped(window); }) |
            std::views::transform([this](const PHLWINDOW& window) {
                                    return SWindowPlacement{.address = std::format("0x{:x}", window), .placement = placementName(m_placements.placementOf(window))};
                                }) |
            std::ranges::to<std::vector>();
        return describeWindows(request, PLACEMENTS);
    }
}

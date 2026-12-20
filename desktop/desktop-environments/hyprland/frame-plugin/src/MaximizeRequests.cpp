// SPDX-License-Identifier: GPL-3.0-only
#include "MaximizeRequests.hpp"

#include <hyprland/src/desktop/view/window/WindowBackend.hpp>
#include <hyprland/src/desktop/view/window/WindowFullscreenPolicy.hpp>

namespace Frame {
    namespace {
        std::optional<Fullscreen::eFullscreenMode> withoutMaximized(std::optional<Fullscreen::eFullscreenMode> mode) {
            return mode == Fullscreen::FSMODE_MAXIMIZED ? std::nullopt : mode;
        }
    }

    CMaximizeRequests::CMaximizeRequests(CWindowPlacements& placements) : m_placements(placements) {}

    void CMaximizeRequests::requestFromClient(RequestClientFullscreen original, Desktop::View::CWindow* window, const Desktop::View::SClientFullscreenRequest& request) {
        if (!request.maximized || !window->mapped() || window->fullscreenPolicy().requestSuppression().maximize) {
            original(window, request);
            return;
        }

        // Hyprland tells every Wayland app it is maximized (CWaylandBackend::setMaximized), so a
        // maximize request from one only says that the user asked to change the state.
        const auto WINDOW      = window->m_self.lock();
        const auto NAMES_STATE = request.origin != Desktop::View::SClientFullscreenRequest::ORIGIN_BACKEND || window->backend().isX11();
        const auto MAXIMIZE    = NAMES_STATE ? *request.maximized : m_placements.placementOf(WINDOW) != ePlacement::MAXIMIZED;
        m_placements.setMaximized(WINDOW, MAXIMIZE);
        original(window, {.fullscreen = request.fullscreen, .maximized = std::nullopt, .fullscreenMonitor = request.fullscreenMonitor, .origin = request.origin});
    }

    void CMaximizeRequests::setFullscreenMode(SetFullscreenMode original, Fullscreen::CFullscreenController* controller, PHLWINDOW window,
                                              std::optional<Fullscreen::eFullscreenMode> internal, std::optional<Fullscreen::eFullscreenMode> client,
                                              std::optional<bool> layoutAware, Fullscreen::eFullscreenMutationContext context) {
        if (window && (internal == Fullscreen::FSMODE_MAXIMIZED || client == Fullscreen::FSMODE_MAXIMIZED))
            m_placements.toggleMaximized(window);

        original(controller, window, withoutMaximized(internal), withoutMaximized(client), layoutAware, context);
    }
}

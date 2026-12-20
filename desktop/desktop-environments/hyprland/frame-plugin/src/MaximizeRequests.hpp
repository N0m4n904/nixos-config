// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "WindowPlacements.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>

#include <optional>

namespace Frame {
    using RequestClientFullscreen = void (*)(Desktop::View::CWindow*, const Desktop::View::SClientFullscreenRequest&);
    using SetFullscreenMode       = void (*)(Fullscreen::CFullscreenController*, PHLWINDOW, std::optional<Fullscreen::eFullscreenMode>, std::optional<Fullscreen::eFullscreenMode>,
                                       std::optional<bool>, Fullscreen::eFullscreenMutationContext);

    // Hyprland keeps one maximized window per workspace and blocks input to the others, so every
    // request to maximize becomes a placement, and only fullscreen requests reach Hyprland.
    class CMaximizeRequests {
      public:
        explicit CMaximizeRequests(CWindowPlacements& placements);

        void requestFromClient(RequestClientFullscreen original, Desktop::View::CWindow* window, const Desktop::View::SClientFullscreenRequest& request);
        void setFullscreenMode(SetFullscreenMode original, Fullscreen::CFullscreenController* controller, PHLWINDOW window, std::optional<Fullscreen::eFullscreenMode> internal,
                               std::optional<Fullscreen::eFullscreenMode> client, std::optional<bool> layoutAware, Fullscreen::eFullscreenMutationContext context);

      private:
        CWindowPlacements& m_placements;
    };
}

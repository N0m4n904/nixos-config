// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "Placement.hpp"

#include <hyprland/src/desktop/DesktopTypes.hpp>
#include <hyprland/src/helpers/math/Math.hpp>
#include <hyprland/src/helpers/signal/Signal.hpp>

#include <optional>
#include <unordered_map>

namespace Layout {
    class ITarget;
}

namespace Layout::Supplementary {
    class CDragStateController;
}

namespace Frame {
    class CWindowPlacements {
      public:
        CWindowPlacements();

        ePlacement          placementOf(const PHLWINDOW& window) const;
        void                place(const PHLWINDOW& window, ePlacement placement);
        void                setMaximized(const PHLWINDOW& window, bool maximized);
        void                toggleMaximized(const PHLWINDOW& window);
        void                releaseForDrag(const Layout::Supplementary::CDragStateController& drag);
        CBox                snappedAreaOf(const PHLWINDOW& window, const PHLWORKSPACE& workspace, eSnapSide side) const;
        std::optional<CBox> placedBoxOf(const Layout::ITarget& target) const;

        CSignalT<PHLWINDOW> m_changed;

      private:
        struct SPlacedWindow {
            ePlacement placement;
            ePlacement beforeMaximized;
            CBox       freeBox;
        };

        void                                            release(const PHLWINDOW& window, const CBox& freeBox);
        void                                            refit();
        void                                            reportChange(const PHLWINDOW& window);

        std::unordered_map<PHLWINDOWREF, SPlacedWindow> m_placed;
        CHyprSignalListener                             m_closed;
        CHyprSignalListener                             m_monitorsArranged;
        CHyprSignalListener                             m_layerOpened;
    };
}

// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "SnapGeometry.hpp"

#include <hyprland/src/desktop/DesktopTypes.hpp>
#include <hyprland/src/helpers/math/Math.hpp>
#include <hyprland/src/helpers/signal/Signal.hpp>

#include <optional>
#include <unordered_map>
#include <vector>

namespace Event {
    struct SRenderStageEvent;
}

namespace Layout::Supplementary {
    class CDragStateController;
}

namespace Frame {
    class CEdgeSnap {
      public:
        CEdgeSnap();

        void restoreBeforeDrag(const Layout::Supplementary::CDragStateController& drag);

      private:
        struct SNeighbours {
            std::vector<PHLWINDOWREF> windows;
            CBox                      area;

            bool                      operator==(const SNeighbours&) const = default;
        };

        struct SSnap {
            PHLWINDOWREF               window;
            PHLMONITORREF              monitor;
            PHLWORKSPACEREF            workspace;
            eSnapSide                  side;
            CBox                       area;
            std::optional<SNeighbours> neighbours;

            bool                       operator==(const SSnap&) const = default;
        };

        struct SSnappedWindow {
            CBox      snapped;
            eSnapSide side;
            Vector2D  sizeBefore;
        };

        void                        followDrag();
        void                        snapOnRelease();
        void                        drawPreview(const Event::SRenderStageEvent& stage);
        std::optional<SSnap>        planSnap(const PHLWINDOW& window, const PHLMONITOR& monitor, const PHLWORKSPACE& workspace, eSnapSide side) const;
        std::vector<PHLWINDOW>      windowsSnappedTo(const PHLWORKSPACE& workspace, eSnapSide side) const;
        void                        snapToHalf(const PHLWINDOW& window, const CBox& area, eSnapSide side);
        void                        moveSnapped(const PHLWINDOW& window, const CBox& area);

        std::optional<SSnap>        m_snap;
        std::unordered_map<PHLWINDOWREF, SSnappedWindow> m_snapped;
        CHyprSignalListener         m_dragMotion;
        CHyprSignalListener         m_dragEnded;
        CHyprSignalListener         m_renderStage;
    };
}

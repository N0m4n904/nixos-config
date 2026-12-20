// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "WindowPlacements.hpp"

#include <hyprland/src/desktop/DesktopTypes.hpp>
#include <hyprland/src/helpers/math/Math.hpp>
#include <hyprland/src/helpers/signal/Signal.hpp>

#include <optional>

namespace Event {
    struct SRenderStageEvent;
}

namespace Frame {
    class CEdgeSnap {
      public:
        explicit CEdgeSnap(CWindowPlacements& placements);

      private:
        struct SSnap {
            PHLWINDOWREF    window;
            PHLMONITORREF   monitor;
            PHLWORKSPACEREF workspace;
            eSnapSide       side;
            CBox            area;

            bool            operator==(const SSnap&) const = default;
        };

        void                 followDrag();
        void                 snapOnRelease();
        void                 drawPreview(const Event::SRenderStageEvent& stage);

        CWindowPlacements&   m_placements;
        std::optional<SSnap> m_snap;
        CHyprSignalListener  m_dragMotion;
        CHyprSignalListener  m_dragEnded;
        CHyprSignalListener  m_renderStage;
    };
}

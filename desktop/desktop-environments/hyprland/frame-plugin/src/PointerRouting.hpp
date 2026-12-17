// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "TitleBars.hpp"

#include <hyprland/src/devices/IPointer.hpp>

#include <optional>

class CInputManager;

namespace Event {
    struct SCallbackInfo;
}

namespace Frame {
    using MouseMoveUnified = void (*)(CInputManager* input, uint32_t time, bool refocus, bool mouse, std::optional<Vector2D> overridePos, bool pointerOnly);

    class CPointerRouting {
      public:
        explicit CPointerRouting(const CTitleBars& titleBars);

        void moveUnified(MouseMoveUnified original, CInputManager* input, uint32_t time, bool refocus, bool mouse, std::optional<Vector2D> overridePos, bool pointerOnly);

      private:
        void                routeMotion(const Vector2D& coordinates, Event::SCallbackInfo& info);
        void                trackButton(const IPointer::SButtonEvent& event);
        SP<CTitleBar>       barTakingMotionAt(const Vector2D& coordinates) const;

        const CTitleBars&   m_titleBars;
        WP<CTitleBar>       m_pressedBar;
        bool                m_reportingLeave = false;
        CHyprSignalListener m_motion;
        CHyprSignalListener m_button;
    };
}

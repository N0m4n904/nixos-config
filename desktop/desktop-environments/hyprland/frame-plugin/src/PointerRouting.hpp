// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "TitleBars.hpp"

#include <hyprland/src/devices/IPointer.hpp>

namespace Event {
    struct SCallbackInfo;
}

namespace Frame {
    class CPointerRouting {
      public:
        explicit CPointerRouting(const CTitleBars& titleBars);

      private:
        void                routeMotion(const Vector2D& coordinates, Event::SCallbackInfo& info);
        void                trackButton(const IPointer::SButtonEvent& event);

        const CTitleBars&   m_titleBars;
        WP<CTitleBar>       m_pressedBar;
        CHyprSignalListener m_motion;
        CHyprSignalListener m_button;
    };
}

// SPDX-License-Identifier: GPL-3.0-only
#include "PointerRouting.hpp"

#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/layout/LayoutManager.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>

namespace Frame {
    CPointerRouting::CPointerRouting(const CTitleBars& titleBars) :
        m_titleBars(titleBars),
        m_motion(Event::bus()->m_events.input.mouse.move.listen([this](Vector2D coordinates, Event::SCallbackInfo& info) { routeMotion(coordinates, info); })),
        m_button(Event::bus()->m_events.input.mouse.button.listen([this](IPointer::SButtonEvent event, Event::SCallbackInfo&) { trackButton(event); })) {}

    void CPointerRouting::routeMotion(const Vector2D& coordinates, Event::SCallbackInfo& info) {
        if (g_layoutManager->dragController()->target()) {
            m_pressedBar.reset();
            return;
        }

        auto bar = m_pressedBar.lock();
        if (!bar)
            bar = m_titleBars.barAt(coordinates);
        if (!bar)
            return;

        info.cancelled = true;
        bar->pointAt(coordinates);
    }

    void CPointerRouting::trackButton(const IPointer::SButtonEvent& event) {
        if (event.state == WL_POINTER_BUTTON_STATE_PRESSED)
            m_pressedBar = m_titleBars.barAt(g_pInputManager->getMouseCoordsInternal());
        else
            m_pressedBar.reset();
    }
}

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

    void CPointerRouting::moveUnified(MouseMoveUnified original, CInputManager* input, uint32_t time, bool refocus, bool mouse, std::optional<Vector2D> overridePos,
                                      bool pointerOnly) {
        if (g_layoutManager->dragController()->target() || m_reportingLeave) {
            original(input, time, refocus, mouse, overridePos, pointerOnly);
            return;
        }

        const auto COORDINATES = overridePos.value_or(input->getMouseCoordsInternal()).floor();
        const auto BAR         = barTakingMotionAt(COORDINATES);
        if (pointerOnly && BAR) {
            BAR->pointAt(COORDINATES);
            return;
        }

        // Hyprland drops a move onto the pixel it reported last, and moves over a bar are never reported, so leaving a bar onto the pixel before it reports nothing.
        if (!pointerOnly && !BAR && m_titleBars.holdPointerFocus()) {
            m_reportingLeave = true;
            input->simulateMouseMovement();
            m_reportingLeave = false;
        }

        original(input, time, refocus, mouse, overridePos, pointerOnly);
    }

    void CPointerRouting::routeMotion(const Vector2D& coordinates, Event::SCallbackInfo& info) {
        if (g_layoutManager->dragController()->target()) {
            m_pressedBar.reset();
            return;
        }

        const auto BAR = barTakingMotionAt(coordinates);
        if (!BAR)
            return;

        info.cancelled = true;
        BAR->pointAt(coordinates);
    }

    void CPointerRouting::trackButton(const IPointer::SButtonEvent& event) {
        if (event.state == WL_POINTER_BUTTON_STATE_PRESSED)
            m_pressedBar = m_titleBars.barAt(g_pInputManager->getMouseCoordsInternal());
        else
            m_pressedBar.reset();
    }

    SP<CTitleBar> CPointerRouting::barTakingMotionAt(const Vector2D& coordinates) const {
        if (const auto PRESSED = m_pressedBar.lock())
            return PRESSED;
        return m_titleBars.barAt(coordinates);
    }
}

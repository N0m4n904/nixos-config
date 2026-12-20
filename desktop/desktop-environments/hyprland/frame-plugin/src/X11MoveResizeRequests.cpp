// SPDX-License-Identifier: GPL-3.0-only
#include "X11MoveResizeRequests.hpp"

#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/layout/LayoutManager.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/xwayland/XWayland.hpp>

#include <algorithm>
#include <array>

namespace Frame {
    namespace {
        using enum Desktop::View::eBackendResizeEdge;

        // _NET_WM_MOVERESIZE directions, https://specifications.freedesktop.org/wm-spec/1.5/ar01s04.html#id-1.5.4 (checked 2026-12-20):
        // 0 to 7 size from an edge, starting top left and going clockwise.
        constexpr std::array SIZE_EDGES{
            BACKEND_RESIZE_EDGE_TOP_LEFT,     BACKEND_RESIZE_EDGE_TOP,    BACKEND_RESIZE_EDGE_TOP_RIGHT,   BACKEND_RESIZE_EDGE_RIGHT,
            BACKEND_RESIZE_EDGE_BOTTOM_RIGHT, BACKEND_RESIZE_EDGE_BOTTOM, BACKEND_RESIZE_EDGE_BOTTOM_LEFT, BACKEND_RESIZE_EDGE_LEFT,
        };
        constexpr uint32_t MOVE   = 8;
        constexpr uint32_t CANCEL = 11;

        PHLWINDOW x11WindowOf(xcb_window_t id) {
            const auto  CLIENT  = Desktop::View::SBackendClientID{.type = Desktop::View::eBackendType::WINDOW_BACKEND_X11, .id = id};
            const auto& WINDOWS = Desktop::windowState()->windows();
            const auto  FOUND   = std::ranges::find_if(WINDOWS, [&CLIENT](const PHLWINDOW& window) { return window->backend().clientID() == CLIENT; });
            return FOUND == WINDOWS.end() ? nullptr : *FOUND;
        }

        void endDragOf(const PHLWINDOW& window) {
            const auto TARGET = g_layoutManager->dragController()->target();
            if (TARGET && TARGET->window() == window)
                g_layoutManager->endDragTarget();
        }
    }

    void handleX11MoveResizeRequest(HandleClientMessage original, CXWM* xwm, xcb_client_message_event_t* message) {
        const auto WINDOW = message->type == HYPRATOMS.at("_NET_WM_MOVERESIZE") ? x11WindowOf(message->window) : nullptr;
        if (!WINDOW) {
            original(xwm, message);
            return;
        }

        auto&      requests  = WINDOW->backend().m_events;
        const auto DIRECTION = message->data.data32[2];
        if (DIRECTION < SIZE_EDGES.size())
            requests.resizeRequest.emit(SIZE_EDGES[DIRECTION]);
        else if (DIRECTION == MOVE)
            requests.moveRequest.emit();
        else if (DIRECTION == CANCEL)
            endDragOf(WINDOW);
    }
}

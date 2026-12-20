// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <xcb/xproto.h>

class CXWM;

namespace Frame {
    using HandleClientMessage = void (*)(CXWM*, xcb_client_message_event_t*);

    // Hyprland advertises _NET_WM_MOVERESIZE to X11 clients but ignores the message, so apps that
    // draw their own title bar, like Steam, could not be moved or resized through it.
    void handleX11MoveResizeRequest(HandleClientMessage original, CXWM* xwm, xcb_client_message_event_t* message);
}

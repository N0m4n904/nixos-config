// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "FrameMode.hpp"

#include <hyprland/src/helpers/memory/Memory.hpp>
#include <hyprland/src/helpers/signal/Signal.hpp>
#include <hyprland/src/protocols/XDGDecoration.hpp>

#include <cstdint>
#include <optional>
#include <utility>
#include <vector>

class CServerDecorationKDE;
class CWLSurfaceResource;

namespace Frame {
    class CDecorationRequests {
      public:
        CDecorationRequests();

        zxdgToplevelDecorationV1Mode      answerXdgCreated(CXDGDecoration* decoration);
        zxdgToplevelDecorationV1Mode      answerXdgRequest(CXDGDecoration* decoration, uint32_t mode);
        zxdgToplevelDecorationV1Mode      answerXdgRelease(CXDGDecoration* decoration);
        void                              forgetXdg(CXDGDecoration* decoration);

        uint32_t                          answerKdeCreated(CServerDecorationKDE* decoration);
        uint32_t                          answerKdeRequest(CServerDecorationKDE* decoration, uint32_t mode);
        void                              forgetKde(CServerDecorationKDE* decoration);

        std::optional<eDecorationRequest> requestOf(const SP<CWLSurfaceResource>& surface) const;

        CSignalT<SP<CWLSurfaceResource>>  m_changed;

      private:
        using XdgSurface = std::pair<CXDGDecoration*, WP<CWLSurfaceResource>>;

        SP<CWLSurfaceResource>                                             surfaceOf(CXDGDecoration* decoration);
        void                                                               record(const SP<CWLSurfaceResource>& surface, std::optional<eDecorationRequest> request);

        std::vector<std::pair<WP<CWLSurfaceResource>, eDecorationRequest>> m_requests;
        // The toplevel resource of an XDG decoration can be gone before the decoration when a
        // client disconnects, so its surface is looked up while the toplevel still lives.
        std::vector<XdgSurface>                                            m_xdgSurfaces;
    };
}

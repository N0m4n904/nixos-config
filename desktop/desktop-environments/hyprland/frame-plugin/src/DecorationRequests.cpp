// SPDX-License-Identifier: GPL-3.0-only
#include "DecorationRequests.hpp"

#include "DecorationObjects.hpp"

#include <hyprland/src/protocols/ServerDecorationKDE.hpp>
#include <hyprland/src/protocols/XDGShell.hpp>
#include <hyprland/src/protocols/core/Compositor.hpp>

#include <algorithm>

namespace Frame {
    namespace {
        std::optional<eDecorationRequest> parseXdgMode(uint32_t mode) {
            switch (mode) {
                case ZXDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE: return eDecorationRequest::SERVER_SIDE;
                case ZXDG_TOPLEVEL_DECORATION_V1_MODE_CLIENT_SIDE: return eDecorationRequest::CLIENT_SIDE;
                default: return std::nullopt;
            }
        }

        zxdgToplevelDecorationV1Mode xdgMode(eDecorationRequest request) {
            return request == eDecorationRequest::SERVER_SIDE ? ZXDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE : ZXDG_TOPLEVEL_DECORATION_V1_MODE_CLIENT_SIDE;
        }

        std::optional<eDecorationRequest> parseKdeMode(uint32_t mode) {
            switch (mode) {
                case ORG_KDE_KWIN_SERVER_DECORATION_MANAGER_MODE_SERVER: return eDecorationRequest::SERVER_SIDE;
                case ORG_KDE_KWIN_SERVER_DECORATION_MANAGER_MODE_CLIENT:
                case ORG_KDE_KWIN_SERVER_DECORATION_MANAGER_MODE_NONE: return eDecorationRequest::CLIENT_SIDE;
                default: return std::nullopt;
            }
        }

        SP<CWLSurfaceResource> surfaceOfLiveToplevel(CXDGDecoration* decoration) {
            const auto TOPLEVEL = CXDGToplevelResource::fromResource(decoration->toplevelResource());
            const auto XDG      = TOPLEVEL ? TOPLEVEL->m_owner.lock() : nullptr;
            return XDG ? XDG->m_surface.lock() : nullptr;
        }
    }

    CDecorationRequests::CDecorationRequests() {
        for (const auto& [toplevel, decoration] : xdgDecorationObjects())
            record(surfaceOf(decoration.get()), parseXdgMode(decoration->mostRecentlySent));
        for (const auto& decoration : kdeDecorationObjects())
            record(decoration->m_surf, parseKdeMode(decoration->m_mostRecentlySent));
    }

    zxdgToplevelDecorationV1Mode CDecorationRequests::answerXdgCreated(CXDGDecoration* decoration) {
        record(surfaceOf(decoration), eDecorationRequest::SERVER_SIDE);
        return ZXDG_TOPLEVEL_DECORATION_V1_MODE_SERVER_SIDE;
    }

    zxdgToplevelDecorationV1Mode CDecorationRequests::answerXdgRequest(CXDGDecoration* decoration, uint32_t mode) {
        const auto REQUEST = parseXdgMode(mode).value_or(eDecorationRequest::SERVER_SIDE);
        record(surfaceOf(decoration), REQUEST);
        return xdgMode(REQUEST);
    }

    zxdgToplevelDecorationV1Mode CDecorationRequests::answerXdgRelease(CXDGDecoration* decoration) {
        return answerXdgCreated(decoration);
    }

    void CDecorationRequests::forgetXdg(CXDGDecoration* decoration) {
        const auto KNOWN = std::ranges::find(m_xdgSurfaces, decoration, &XdgSurface::first);
        if (KNOWN == m_xdgSurfaces.end())
            return;

        const auto SURFACE = KNOWN->second.lock();
        m_xdgSurfaces.erase(KNOWN);
        record(SURFACE, std::nullopt);
    }

    SP<CWLSurfaceResource> CDecorationRequests::surfaceOf(CXDGDecoration* decoration) {
        const auto KNOWN = std::ranges::find(m_xdgSurfaces, decoration, &XdgSurface::first);
        if (KNOWN != m_xdgSurfaces.end())
            return KNOWN->second.lock();

        const auto SURFACE = surfaceOfLiveToplevel(decoration);
        m_xdgSurfaces.emplace_back(decoration, SURFACE);
        return SURFACE;
    }

    uint32_t CDecorationRequests::answerKdeCreated(CServerDecorationKDE* decoration) {
        record(decoration->m_surf, eDecorationRequest::SERVER_SIDE);
        return ORG_KDE_KWIN_SERVER_DECORATION_MANAGER_MODE_SERVER;
    }

    uint32_t CDecorationRequests::answerKdeRequest(CServerDecorationKDE* decoration, uint32_t mode) {
        const auto REQUEST = parseKdeMode(mode);
        if (!REQUEST)
            return answerKdeCreated(decoration);

        record(decoration->m_surf, REQUEST);
        return mode;
    }

    void CDecorationRequests::forgetKde(CServerDecorationKDE* decoration) {
        record(decoration->m_surf, std::nullopt);
    }

    std::optional<eDecorationRequest> CDecorationRequests::requestOf(const SP<CWLSurfaceResource>& surface) const {
        const auto FOUND = std::ranges::find_if(m_requests, [&surface](const auto& entry) { return entry.first == surface; });
        return FOUND == m_requests.end() ? std::nullopt : std::optional{FOUND->second};
    }

    void CDecorationRequests::record(const SP<CWLSurfaceResource>& surface, std::optional<eDecorationRequest> request) {
        if (!surface)
            return;

        std::erase_if(m_requests, [](const auto& entry) { return entry.first.expired(); });
        if (requestOf(surface) == request)
            return;

        std::erase_if(m_requests, [&surface](const auto& entry) { return entry.first == surface; });
        if (request)
            m_requests.emplace_back(surface, *request);
        m_changed.emit(surface);
    }
}

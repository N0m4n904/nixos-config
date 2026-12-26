// SPDX-License-Identifier: GPL-3.0-only
#include "DecorationRequests.hpp"
#include "EdgeSnap.hpp"
#include "FrameModes.hpp"
#include "MaximizeRequests.hpp"
#include "PlacementReport.hpp"
#include "PluginHandle.hpp"
#include "PointerRouting.hpp"
#include "TitleBars.hpp"
#include "TopBarZone.hpp"
#include "WindowPlacements.hpp"
#include "WindowShadows.hpp"
#include "X11MoveResizeRequests.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/layout/target/WindowTarget.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/plugins/HookSystem.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/protocols/ServerDecorationKDE.hpp>
#include <hyprland/src/render/Renderer.hpp>

#include <format>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace {
    struct SFramePlugin {
        Frame::CWindowPlacements    placements;
        Frame::CTitleBars           titleBars{placements};
        Frame::CPointerRouting      pointerRouting{titleBars};
        Frame::CDecorationRequests  decorationRequests;
        Frame::CFrameModes          frameModes{decorationRequests};
        Frame::CEdgeSnap            edgeSnap{placements};
        Frame::CMaximizeRequests    maximizeRequests{placements};
        Frame::CPlacementReport     placementReport{placements};
        Frame::CWindowShadows       windowShadows{placements};
        std::vector<CFunctionHook*> hooks;
        CFunctionHook*              mapWindowHook         = nullptr;
        CFunctionHook*              mouseMoveHook         = nullptr;
        CFunctionHook*              xdgDecorationGoneHook = nullptr;
        CFunctionHook*              kdeDecorationGoneHook = nullptr;
        CFunctionHook*              placeWindowHook       = nullptr;
        CFunctionHook*              updateDragWindowHook  = nullptr;
        CFunctionHook*              clientFullscreenHook  = nullptr;
        CFunctionHook*              fullscreenModeHook    = nullptr;
        CFunctionHook*              clientMessageHook     = nullptr;
    };

    UP<SFramePlugin> g_plugin;

    void mapWindowUnlessTitleBar(Desktop::View::CWindow* window) {
        if (Frame::isTitleBar(*window)) {
            g_plugin->titleBars.adopt(window->m_self.lock());
            return;
        }

        using MapWindow = void (*)(Desktop::View::CWindow*);
        reinterpret_cast<MapWindow>(g_plugin->mapWindowHook->m_original)(window);
    }

    void moveMouseAroundTitleBars(CInputManager* input, uint32_t time, bool refocus, bool mouse, std::optional<Vector2D> overridePos, bool pointerOnly) {
        const auto ORIGINAL = reinterpret_cast<Frame::MouseMoveUnified>(g_plugin->mouseMoveHook->m_original);
        g_plugin->pointerRouting.moveUnified(ORIGINAL, input, time, refocus, mouse, overridePos, pointerOnly);
    }

    zxdgToplevelDecorationV1Mode answerXdgCreated(CXDGDecoration* decoration) {
        return g_plugin->decorationRequests.answerXdgCreated(decoration);
    }

    zxdgToplevelDecorationV1Mode answerXdgRequest(CXDGDecoration* decoration, uint32_t mode) {
        return g_plugin->decorationRequests.answerXdgRequest(decoration, mode);
    }

    zxdgToplevelDecorationV1Mode answerXdgRelease(CXDGDecoration* decoration) {
        return g_plugin->decorationRequests.answerXdgRelease(decoration);
    }

    void forgetXdgDecoration(CXDGDecorationProtocol* protocol, CXDGDecoration* decoration) {
        g_plugin->decorationRequests.forgetXdg(decoration);
        using DestroyDecoration = void (*)(CXDGDecorationProtocol*, CXDGDecoration*);
        reinterpret_cast<DestroyDecoration>(g_plugin->xdgDecorationGoneHook->m_original)(protocol, decoration);
    }

    uint32_t answerKdeCreated(CServerDecorationKDE* decoration) {
        return g_plugin->decorationRequests.answerKdeCreated(decoration);
    }

    uint32_t answerKdeRequest(CServerDecorationKDE* decoration, uint32_t mode) {
        return g_plugin->decorationRequests.answerKdeRequest(decoration, mode);
    }

    void forgetKdeDecoration(CServerDecorationKDEProtocol* protocol, CServerDecorationKDE* decoration) {
        g_plugin->decorationRequests.forgetKde(decoration);
        using DestroyResource = void (*)(CServerDecorationKDEProtocol*, CServerDecorationKDE*);
        reinterpret_cast<DestroyResource>(g_plugin->kdeDecorationGoneHook->m_original)(protocol, decoration);
    }

    void placeWindow(Layout::CWindowTarget* target, const Layout::STargetBox& box, uint8_t flags) {
        using PlaceWindow  = void (*)(Layout::CWindowTarget*, const Layout::STargetBox&, uint8_t);
        const auto PLACED  = g_plugin->placements.placedBoxOf(*target);
        reinterpret_cast<PlaceWindow>(g_plugin->placeWindowHook->m_original)(target, PLACED ? Layout::STargetBox{.logicalBox = *PLACED, .visualBox = {}} : Frame::placedBelowTopBar(*target, box), flags);
    }

    bool releasePlacedBeforeDrag(Layout::Supplementary::CDragStateController* drag) {
        g_plugin->placements.releaseForDrag(*drag);
        using UpdateDragWindow = bool (*)(Layout::Supplementary::CDragStateController*);
        return reinterpret_cast<UpdateDragWindow>(g_plugin->updateDragWindowHook->m_original)(drag);
    }

    void placeClientMaximizeRequest(Desktop::View::CWindow* window, const Desktop::View::SClientFullscreenRequest& request) {
        const auto ORIGINAL = reinterpret_cast<Frame::RequestClientFullscreen>(g_plugin->clientFullscreenHook->m_original);
        g_plugin->maximizeRequests.requestFromClient(ORIGINAL, window, request);
    }

    void placeMaximizedMode(Fullscreen::CFullscreenController* controller, PHLWINDOW window, std::optional<Fullscreen::eFullscreenMode> internal,
                            std::optional<Fullscreen::eFullscreenMode> client, std::optional<bool> layoutAware, Fullscreen::eFullscreenMutationContext context) {
        const auto ORIGINAL = reinterpret_cast<Frame::SetFullscreenMode>(g_plugin->fullscreenModeHook->m_original);
        g_plugin->maximizeRequests.setFullscreenMode(ORIGINAL, controller, std::move(window), internal, client, layoutAware, context);
    }

    void handleX11ClientMessage(CXWM* xwm, xcb_client_message_event_t* message) {
        Frame::handleX11MoveResizeRequest(reinterpret_cast<Frame::HandleClientMessage>(g_plugin->clientMessageHook->m_original), xwm, message);
    }

    CFunctionHook* hookMember(std::string_view member, void* replacement) {
        const auto NAME = std::string{member.substr(member.rfind("::") + 2)};
        for (const auto& match : HyprlandAPI::findFunctionsByName(Frame::g_handle, NAME)) {
            if (!match.demangled.contains(member))
                continue;

            const auto HOOK = HyprlandAPI::createFunctionHook(Frame::g_handle, match.address, replacement);
            if (HOOK && HOOK->hook())
                return g_plugin->hooks.emplace_back(HOOK);

            if (HOOK)
                HyprlandAPI::removeFunctionHook(Frame::g_handle, HOOK);
            throw std::runtime_error(std::format("[hyprland-frame] {} could not be hooked", member));
        }
        throw std::runtime_error(std::format("[hyprland-frame] {} was not found", member));
    }

    void removeHooks() {
        for (const auto HOOK : g_plugin->hooks)
            HyprlandAPI::removeFunctionHook(Frame::g_handle, HOOK);
        g_plugin->hooks.clear();
    }
}

APICALL EXPORT std::string PLUGIN_API_VERSION() {
    return HYPRLAND_API_VERSION;
}

APICALL EXPORT PLUGIN_DESCRIPTION_INFO PLUGIN_INIT(HANDLE handle) {
    Frame::g_handle = handle;

    if (std::string_view{__hyprland_api_get_hash()} != __hyprland_api_get_client_hash())
        throw std::runtime_error("[hyprland-frame] built against a different Hyprland than the one running");

    g_plugin = makeUnique<SFramePlugin>();
    try {
        g_plugin->mapWindowHook = hookMember("Desktop::View::CWindow::mapWindow", reinterpret_cast<void*>(&mapWindowUnlessTitleBar));
        g_plugin->mouseMoveHook = hookMember("CInputManager::mouseMoveUnified", reinterpret_cast<void*>(&moveMouseAroundTitleBars));
        hookMember("CXDGDecoration::xdgDefaultModeCSD", reinterpret_cast<void*>(&answerXdgCreated));
        hookMember("CXDGDecoration::xdgModeOnRequestCSD", reinterpret_cast<void*>(&answerXdgRequest));
        hookMember("CXDGDecoration::xdgModeOnReleaseCSD", reinterpret_cast<void*>(&answerXdgRelease));
        g_plugin->xdgDecorationGoneHook = hookMember("CXDGDecorationProtocol::destroyDecoration", reinterpret_cast<void*>(&forgetXdgDecoration));
        hookMember("CServerDecorationKDE::kdeDefaultModeCSD", reinterpret_cast<void*>(&answerKdeCreated));
        hookMember("CServerDecorationKDE::kdeModeOnRequestCSD", reinterpret_cast<void*>(&answerKdeRequest));
        g_plugin->kdeDecorationGoneHook = hookMember("CServerDecorationKDEProtocol::destroyResource", reinterpret_cast<void*>(&forgetKdeDecoration));
        g_plugin->placeWindowHook       = hookMember("Layout::CWindowTarget::setPositionGlobal", reinterpret_cast<void*>(&placeWindow));
        g_plugin->updateDragWindowHook  = hookMember("Layout::Supplementary::CDragStateController::updateDragWindow", reinterpret_cast<void*>(&releasePlacedBeforeDrag));
        g_plugin->clientFullscreenHook  = hookMember("Desktop::View::CWindow::requestClientFullscreen", reinterpret_cast<void*>(&placeClientMaximizeRequest));
        g_plugin->fullscreenModeHook    = hookMember("Fullscreen::CFullscreenController::setFullscreenMode", reinterpret_cast<void*>(&placeMaximizedMode));
        g_plugin->clientMessageHook     = hookMember("CXWM::handleClientMessage", reinterpret_cast<void*>(&handleX11ClientMessage));
    } catch (...) {
        removeHooks();
        g_plugin.reset();
        throw;
    }

    g_plugin->titleBars.adoptMappedBars();
    return {"hyprland-frame", "Draws the lavashell title bars of hyprland-frame as window decorations", "nixos-config", "0.1"};
}

APICALL EXPORT void PLUGIN_EXIT() {
    removeHooks();
    g_plugin.reset();
    g_pHyprRenderer->context().m_pass.removeAllOfType("CTitleBarPassElement");
}

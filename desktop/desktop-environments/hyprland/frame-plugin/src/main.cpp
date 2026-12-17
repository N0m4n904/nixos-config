// SPDX-License-Identifier: GPL-3.0-only
#include "FrameAppId.hpp"
#include "PluginHandle.hpp"
#include "PointerRouting.hpp"
#include "TitleBars.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/plugins/HookSystem.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/render/Renderer.hpp>

#include <stdexcept>
#include <string_view>

namespace {
    struct SFramePlugin {
        Frame::CTitleBars      titleBars;
        Frame::CPointerRouting pointerRouting{titleBars};
        CFunctionHook*         mapWindowHook = nullptr;
    };

    UP<SFramePlugin> g_plugin;

    void mapWindowUnlessTitleBar(Desktop::View::CWindow* window) {
        if (window->backend().metadata().appID == Frame::FRAME_APP_ID) {
            g_plugin->titleBars.adopt(window->m_self.lock());
            return;
        }

        using MapWindow = void (*)(Desktop::View::CWindow*);
        reinterpret_cast<MapWindow>(g_plugin->mapWindowHook->m_original)(window);
    }

    CFunctionHook* createMapWindowHook() {
        for (const auto& match : HyprlandAPI::findFunctionsByName(Frame::g_handle, "mapWindow")) {
            if (match.demangled.contains("Desktop::View::CWindow::mapWindow"))
                return HyprlandAPI::createFunctionHook(Frame::g_handle, match.address, reinterpret_cast<void*>(&mapWindowUnlessTitleBar));
        }
        return nullptr;
    }
}

APICALL EXPORT std::string PLUGIN_API_VERSION() {
    return HYPRLAND_API_VERSION;
}

APICALL EXPORT PLUGIN_DESCRIPTION_INFO PLUGIN_INIT(HANDLE handle) {
    Frame::g_handle = handle;

    if (std::string_view{__hyprland_api_get_hash()} != __hyprland_api_get_client_hash())
        throw std::runtime_error("[hyprland-frame] built against a different Hyprland than the one running");

    const auto HOOK = createMapWindowHook();
    if (!HOOK)
        throw std::runtime_error("[hyprland-frame] CWindow::mapWindow was not found");

    g_plugin                = makeUnique<SFramePlugin>();
    g_plugin->mapWindowHook = HOOK;
    if (!HOOK->hook()) {
        g_plugin.reset();
        throw std::runtime_error("[hyprland-frame] CWindow::mapWindow could not be hooked");
    }

    return {"hyprland-frame", "Draws the lavashell title bars of hyprland-frame as window decorations", "nixos-config", "0.1"};
}

APICALL EXPORT void PLUGIN_EXIT() {
    HyprlandAPI::removeFunctionHook(Frame::g_handle, g_plugin->mapWindowHook);
    g_plugin.reset();
    g_pHyprRenderer->context().m_pass.removeAllOfType("CTitleBarPassElement");
}

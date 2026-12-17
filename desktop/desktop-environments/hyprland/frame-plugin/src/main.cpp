// SPDX-License-Identifier: GPL-3.0-only
#include "FrameAppId.hpp"
#include "PluginHandle.hpp"
#include "PointerRouting.hpp"
#include "TitleBars.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/plugins/HookSystem.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/render/Renderer.hpp>

#include <format>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>

namespace {
    struct SFramePlugin {
        Frame::CTitleBars      titleBars;
        Frame::CPointerRouting pointerRouting{titleBars};
        CFunctionHook*         mapWindowHook = nullptr;
        CFunctionHook*         mouseMoveHook = nullptr;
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

    void moveMouseAroundTitleBars(CInputManager* input, uint32_t time, bool refocus, bool mouse, std::optional<Vector2D> overridePos, bool pointerOnly) {
        const auto ORIGINAL = reinterpret_cast<Frame::MouseMoveUnified>(g_plugin->mouseMoveHook->m_original);
        g_plugin->pointerRouting.moveUnified(ORIGINAL, input, time, refocus, mouse, overridePos, pointerOnly);
    }

    CFunctionHook* hookMember(std::string_view member, void* replacement) {
        const auto NAME = std::string{member.substr(member.rfind("::") + 2)};
        for (const auto& match : HyprlandAPI::findFunctionsByName(Frame::g_handle, NAME)) {
            if (!match.demangled.contains(member))
                continue;

            const auto HOOK = HyprlandAPI::createFunctionHook(Frame::g_handle, match.address, replacement);
            if (HOOK && HOOK->hook())
                return HOOK;

            if (HOOK)
                HyprlandAPI::removeFunctionHook(Frame::g_handle, HOOK);
            throw std::runtime_error(std::format("[hyprland-frame] {} could not be hooked", member));
        }
        throw std::runtime_error(std::format("[hyprland-frame] {} was not found", member));
    }

    void removeHooks() {
        for (const auto HOOK : {g_plugin->mapWindowHook, g_plugin->mouseMoveHook}) {
            if (HOOK)
                HyprlandAPI::removeFunctionHook(Frame::g_handle, HOOK);
        }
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
    } catch (...) {
        removeHooks();
        g_plugin.reset();
        throw;
    }

    return {"hyprland-frame", "Draws the lavashell title bars of hyprland-frame as window decorations", "nixos-config", "0.1"};
}

APICALL EXPORT void PLUGIN_EXIT() {
    removeHooks();
    g_plugin.reset();
    g_pHyprRenderer->context().m_pass.removeAllOfType("CTitleBarPassElement");
}

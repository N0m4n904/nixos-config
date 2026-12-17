// SPDX-License-Identifier: GPL-3.0-only
#include "FrameModes.hpp"

#include "PluginHandle.hpp"

#include <hyprland/src/debug/log/Logger.hpp>
#include <hyprland/src/desktop/rule/windowRule/WindowRuleApplicator.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/ipc/s2/S2.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>

#include <glaze/glaze.hpp>

#include <algorithm>
#include <format>
#include <ranges>
#include <string>

namespace Frame {
    namespace {
        constexpr std::string_view RULE_KEY = "frame:mode";
        constexpr std::string_view EVENT    = "framemode";
        constexpr std::string_view QUERY    = "framemodes";

        struct SWindowFrameMode {
            std::string      address;
            std::string_view mode;
        };

        std::string describeAsJson(const std::vector<SWindowFrameMode>& modes) {
            std::string json;
            if (const auto ERROR = glz::write_json(modes, json))
                return std::format("error: the frame modes could not be written: {}", glz::format_error(ERROR, json));
            return json;
        }

        std::string describeAsText(const std::vector<SWindowFrameMode>& modes) {
            std::string text;
            for (const auto& [address, mode] : modes)
                std::format_to(std::back_inserter(text), "{} {}\n", address, mode);
            return text;
        }
    }

    CFrameModes::CFrameModes(CDecorationRequests& requests) :
        m_requests(requests), m_ruleKey(Desktop::Rule::windowEffects()->registerEffect(std::string{RULE_KEY})),
        m_query(HyprlandAPI::registerHyprCtlCommand(g_handle, {.name = std::string{QUERY}, .handler = [this](const auto& request) { return describe(request); }})),
        m_requestChanged(requests.m_changed.listen([this](const SP<CWLSurfaceResource>& surface) { reflectSurface(surface); })),
        m_rulesUpdated(Event::bus()->m_events.window.updateRules.listen([this](PHLWINDOW window) { reflect(window); })),
        m_closed(Event::bus()->m_events.window.close.listen([this](PHLWINDOW window) { forget(window); })) {
        for (const auto& window : Desktop::windowState()->windows() | std::views::filter([](const PHLWINDOW& window) { return validMapped(window); }))
            reflect(window);
    }

    CFrameModes::~CFrameModes() {
        HyprlandAPI::unregisterHyprCtlCommand(g_handle, m_query);
        Desktop::Rule::windowEffects()->unregisterEffect(m_ruleKey);
    }

    void CFrameModes::reflect(const PHLWINDOW& window) {
        std::erase_if(m_published, [](const auto& entry) { return entry.first.expired(); });

        const auto MODE  = modeOf(window);
        const auto FOUND = std::ranges::find_if(m_published, [&window](const auto& entry) { return entry.first == window; });
        if (FOUND != m_published.end() && FOUND->second == MODE)
            return;

        if (FOUND == m_published.end())
            m_published.emplace_back(window, MODE);
        else
            FOUND->second = MODE;
        IPC::Socket2::sock()->postEvent({std::string{EVENT}, std::format("{:x},{}", window, frameModeName(MODE))});
    }

    void CFrameModes::reflectSurface(const SP<CWLSurfaceResource>& surface) {
        for (const auto& window : Desktop::windowState()->windows()) {
            if (validMapped(window) && window->wlSurface()->resource() == surface)
                reflect(window);
        }
    }

    void CFrameModes::forget(const PHLWINDOW& window) {
        std::erase_if(m_published, [&window](const auto& entry) { return entry.first.expired() || entry.first == window; });
    }

    eFrameMode CFrameModes::modeOf(const PHLWINDOW& window) const {
        if (const auto RULED = ruledModeOf(window))
            return *RULED;

        if (window->backend().isX11())
            return frameModeRequested(eDecorationRequest::SERVER_SIDE);
        return frameModeRequested(m_requests.requestOf(window->wlSurface()->resource()));
    }

    std::optional<eFrameMode> CFrameModes::ruledModeOf(const PHLWINDOW& window) const {
        const auto& RULED = window->m_ruleApplicator->m_otherProps.props;
        const auto  FOUND = RULED.find(m_ruleKey);
        if (FOUND == RULED.end() || !FOUND->second)
            return std::nullopt;

        const auto MODE = parseFrameMode(FOUND->second->effect);
        if (!MODE)
            LOG(Log::WARN, "[hyprland-frame] the rule {} = \"{}\" names no frame mode, so {:c} keeps the one its app asked for", RULE_KEY, FOUND->second->effect, window);
        return MODE;
    }

    IPC::Socket1::SResponse CFrameModes::describe(const IPC::Socket1::SRequest& request) const {
        const auto MODES = m_published | std::views::filter([](const auto& entry) { return !entry.first.expired(); }) |
            std::views::transform([](const auto& entry) { return SWindowFrameMode{.address = std::format("0x{:x}", entry.first.lock()), .mode = frameModeName(entry.second)}; }) |
            std::ranges::to<std::vector>();
        return request.format == IPC::Socket1::FORMAT_JSON ? describeAsJson(MODES) : describeAsText(MODES);
    }
}

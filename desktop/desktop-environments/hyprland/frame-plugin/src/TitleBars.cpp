// SPDX-License-Identifier: GPL-3.0-only
#include "TitleBars.hpp"

#include "FrameAppId.hpp"
#include "PluginHandle.hpp"
#include "TopBarZone.hpp"
#include "WindowAddress.hpp"

#include <hyprland/src/debug/log/Logger.hpp>
#include <hyprland/src/desktop/state/FocusState.hpp>
#include <hyprland/src/desktop/state/ViewHitTester.hpp>
#include <hyprland/src/desktop/state/ViewState.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/protocols/LayerShell.hpp>
#include <hyprland/src/state/MonitorState.hpp>

#include <algorithm>
#include <ranges>

namespace Frame {
    namespace {
        PHLWINDOW findOpenWindow(std::uintptr_t address) {
            const auto& WINDOWS = Desktop::windowState()->windows();
            const auto  FOUND   = std::ranges::find_if(WINDOWS, [address](const PHLWINDOW& window) { return validMapped(window) && reinterpret_cast<std::uintptr_t>(window.get()) == address; });
            return FOUND == WINDOWS.end() ? nullptr : *FOUND;
        }

        bool coveredByLayer(Desktop::CViewHitTester& hitTester, const Vector2D& coordinates) {
            const auto MONITOR = State::monitorState()->query().vec(coordinates).run();
            if (!MONITOR)
                return false;

            return std::ranges::any_of(std::array{ZWLR_LAYER_SHELL_V1_LAYER_TOP, ZWLR_LAYER_SHELL_V1_LAYER_OVERLAY}, [&](auto layer) {
                Vector2D surfaceCoordinates;
                PHLLS    found;
                hitTester.layerSurfaceAt(coordinates, &MONITOR->m_layerSurfaceLayers[layer], &surfaceCoordinates, &found);
                return found != nullptr;
            });
        }
    }

    bool isTitleBar(const Desktop::View::CWindow& window) {
        return window.backend().metadata().appID == FRAME_APP_ID;
    }

    CTitleBars::CTitleBars(CWindowPlacements& placements) :
        m_placements(placements), m_activation(Event::bus()->m_events.window.active.listen([this](PHLWINDOW active, Desktop::eFocusReason) { reflectActive(active); })),
        m_placementChanged(placements.m_changed.listen([this](PHLWINDOW window) { reflectMaximized(window); })) {}

    void CTitleBars::adopt(PHLWINDOW bar) {
        const auto TITLE   = bar->backend().metadata().title;
        const auto ADDRESS = parseWindowAddress(TITLE);
        const auto TARGET  = ADDRESS ? findOpenWindow(*ADDRESS) : nullptr;
        if (!TARGET) {
            LOG(Log::WARN, "[hyprland-frame] the title bar {} names no open window", TITLE);
            return;
        }

        auto titleBar = makeShared<CTitleBar>(TARGET, bar, m_placements);
        std::erase_if(m_adopted, [](const WP<CTitleBar>& adopted) { return adopted.expired(); });
        m_adopted.emplace_back(titleBar);
        bar->backend().setActive(Desktop::focusState()->window() == TARGET);
        titleBar->reflectTargetMaximized();
        HyprlandAPI::addWindowDecoration(g_handle, TARGET, std::move(titleBar));
        placeBelowTopBar(TARGET);
    }

    void CTitleBars::adoptMappedBars() {
        const auto MAPPED_BAR = [](const PHLWINDOW& window) { return isTitleBar(*window) && window->backend().isMapped(); };
        for (const auto& bar : Desktop::windowState()->windows() | std::views::filter(MAPPED_BAR))
            adopt(bar);
    }

    SP<CTitleBar> CTitleBars::barAt(const Vector2D& coordinates) const {
        auto       hitTester = Desktop::viewState()->hitTest();
        const auto WINDOW    = hitTester.windowAt(coordinates, Desktop::View::RESERVED_EXTENTS | Desktop::View::INPUT_EXTENTS | Desktop::View::ALLOW_FLOATING);
        if (!WINDOW || WINDOW->hasPopupAt(coordinates) || coveredByLayer(hitTester, coordinates))
            return nullptr;

        for (const auto& adopted : m_adopted | std::views::reverse) {
            if (const auto BAR = adopted.lock(); BAR && BAR->target() == WINDOW && BAR->covers(coordinates))
                return BAR;
        }
        return nullptr;
    }

    bool CTitleBars::holdPointerFocus() const {
        return std::ranges::any_of(m_adopted, [](const WP<CTitleBar>& adopted) {
            const auto BAR = adopted.lock();
            return BAR && BAR->holdsPointerFocus();
        });
    }

    void CTitleBars::reflectActive(PHLWINDOW active) {
        for (const auto& adopted : m_adopted) {
            const auto TITLE_BAR = adopted.lock();
            const auto BAR       = TITLE_BAR ? TITLE_BAR->bar() : nullptr;
            if (BAR)
                BAR->backend().setActive(TITLE_BAR->target() == active);
        }
    }

    void CTitleBars::reflectMaximized(PHLWINDOW window) {
        for (const auto& adopted : m_adopted) {
            if (const auto TITLE_BAR = adopted.lock(); TITLE_BAR && TITLE_BAR->target() == window)
                TITLE_BAR->reflectTargetMaximized();
        }
    }
}

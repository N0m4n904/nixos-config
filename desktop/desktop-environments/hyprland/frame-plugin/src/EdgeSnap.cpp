// SPDX-License-Identifier: GPL-3.0-only
#include "EdgeSnap.hpp"

#include "SnapPreview.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/layout/LayoutManager.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/output/Monitor.hpp>
#include <hyprland/src/render/Renderer.hpp>
#include <hyprland/src/state/MonitorState.hpp>
#include <hyprland/src/workspace/HLWorkspace.hpp>

#include <utility>

namespace Frame {
    namespace {
        PHLWINDOW snappableWindowOf(const Layout::Supplementary::CDragStateController& drag) {
            const auto TARGET = drag.target();
            const auto WINDOW = TARGET ? TARGET->window() : nullptr;
            if (!WINDOW || drag.mode() != MBIND_MOVE || drag.draggingTiled() || !TARGET->floating() || (WINDOW->m_state & Desktop::View::WINDOW_STATE_PINNED) ||
                Fullscreen::controller()->isFullscreen(WINDOW))
                return nullptr;
            return WINDOW;
        }

        PHLWORKSPACE shownWorkspace(const PHLMONITOR& monitor) {
            return monitor->m_activeSpecialWorkspace ? monitor->m_activeSpecialWorkspace : monitor->m_activeWorkspace;
        }
    }

    CEdgeSnap::CEdgeSnap(CWindowPlacements& placements) :
        m_placements(placements), m_dragMotion(g_layoutManager->dragController()->m_events.motion.listen([this] { followDrag(); })),
        m_dragEnded(g_layoutManager->dragController()->m_events.ended.listen([this] { snapOnRelease(); })),
        m_renderStage(Event::bus()->m_events.render.stage.listen([this](const Event::SRenderStageEvent& stage) { drawPreview(stage); })) {}

    void CEdgeSnap::followDrag() {
        const auto WINDOW    = snappableWindowOf(*g_layoutManager->dragController());
        const auto POINTER   = g_pInputManager->getMouseCoordsInternal();
        const auto MONITOR   = State::monitorState()->query().vec(POINTER).run();
        const auto SIDE      = MONITOR ? snapSideAt(MONITOR->logicalBox(), POINTER) : std::nullopt;
        const auto WORKSPACE = MONITOR ? shownWorkspace(MONITOR) : nullptr;

        const auto next = WINDOW && SIDE && WORKSPACE ?
            std::optional{SSnap{.window = WINDOW, .monitor = MONITOR, .workspace = WORKSPACE, .side = *SIDE, .area = m_placements.snappedAreaOf(WINDOW, WORKSPACE, *SIDE)}} :
            std::nullopt;

        if (next == m_snap)
            return;

        for (const auto& shown : {m_snap, next}) {
            if (shown)
                g_pHyprRenderer->damageBox(shown->area);
        }
        m_snap = next;
    }

    void CEdgeSnap::snapOnRelease() {
        const auto SNAP = std::exchange(m_snap, std::nullopt);
        if (!SNAP)
            return;

        g_pHyprRenderer->damageBox(SNAP->area);
        const auto WINDOW    = SNAP->window.lock();
        const auto WORKSPACE = SNAP->workspace.lock();
        if (!validMapped(WINDOW) || !WORKSPACE)
            return;

        WINDOW->layoutTarget()->assignToSpace(WORKSPACE->space());
        m_placements.place(WINDOW, placementAtEdge(SNAP->side));
    }

    void CEdgeSnap::drawPreview(const Event::SRenderStageEvent& stage) {
        if (stage.stage != RENDER_PRE_WINDOW || !m_snap || !stage.context || stage.monitor != m_snap->monitor)
            return;

        auto& ctx = stage.context->get();
        if (ctx.m_data.currentWindow == m_snap->window)
            addSnapPreview(ctx, m_snap->area);
    }
}

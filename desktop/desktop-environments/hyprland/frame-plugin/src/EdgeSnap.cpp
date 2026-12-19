// SPDX-License-Identifier: GPL-3.0-only
#include "EdgeSnap.hpp"

#include "SnapPreview.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/layout/LayoutManager.hpp>
#include <hyprland/src/layout/space/Space.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/output/Monitor.hpp>
#include <hyprland/src/render/Renderer.hpp>
#include <hyprland/src/state/MonitorState.hpp>
#include <hyprland/src/workspace/HLWorkspace.hpp>

#include <algorithm>
#include <functional>
#include <ranges>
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

        double minAreaWidth(const PHLWINDOW& window) {
            const auto EXTENTS = window->getWindowExtentsUnified(Desktop::View::RESERVED_EXTENTS);
            return window->minSize().value_or(Vector2D{}).x + EXTENTS.topLeft.x + EXTENTS.bottomRight.x;
        }

        CBox placeInArea(const PHLWINDOW& window, const CBox& area) {
            const auto TARGET = window->layoutTarget();
            TARGET->setPositionGlobal(CBox{area}.addExtents(window->getWindowExtentsUnified(Desktop::View::RESERVED_EXTENTS) * -1.0));
            return TARGET->position();
        }
    }

    CEdgeSnap::CEdgeSnap() :
        m_dragMotion(g_layoutManager->dragController()->m_events.motion.listen([this] { followDrag(); })),
        m_dragEnded(g_layoutManager->dragController()->m_events.ended.listen([this] { snapOnRelease(); })),
        m_renderStage(Event::bus()->m_events.render.stage.listen([this](const Event::SRenderStageEvent& stage) { drawPreview(stage); })) {}

    void CEdgeSnap::restoreBeforeDrag(const Layout::Supplementary::CDragStateController& drag) {
        const auto TARGET = drag.target();
        const auto WINDOW = TARGET ? TARGET->window() : nullptr;
        if (!WINDOW || !drag.dragThresholdReached() || drag.mode() != MBIND_MOVE)
            return;

        const auto ENTRY = m_snapped.extract(PHLWINDOWREF{WINDOW});
        if (ENTRY.empty() || TARGET->position() != ENTRY.mapped().snapped)
            return;

        TARGET->setPositionGlobal(restoredUnderPointer(ENTRY.mapped().snapped, ENTRY.mapped().sizeBefore, g_pInputManager->getMouseCoordsInternal()));
    }

    void CEdgeSnap::followDrag() {
        const auto WINDOW    = snappableWindowOf(*g_layoutManager->dragController());
        const auto POINTER   = g_pInputManager->getMouseCoordsInternal();
        const auto MONITOR   = State::monitorState()->query().vec(POINTER).run();
        const auto SIDE      = MONITOR ? snapSideAt(MONITOR->logicalBox(), POINTER) : std::nullopt;
        const auto WORKSPACE = MONITOR ? shownWorkspace(MONITOR) : nullptr;

        const auto next = WINDOW && SIDE && WORKSPACE ? planSnap(WINDOW, MONITOR, WORKSPACE, *SIDE) : std::nullopt;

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
        if (SNAP->side == eSnapSide::TOP)
            WINDOW->requestClientFullscreen({
                .fullscreen        = std::nullopt,
                .maximized         = true,
                .fullscreenMonitor = std::nullopt,
                .origin            = Desktop::View::SClientFullscreenRequest::ORIGIN_FOREIGN_TOPLEVEL,
            });
        else
            snapToHalf(WINDOW, SNAP->area, SNAP->side);

        if (!SNAP->neighbours)
            return;
        for (const auto& neighbour : SNAP->neighbours->windows) {
            if (const auto NEIGHBOUR = neighbour.lock(); validMapped(NEIGHBOUR))
                moveSnapped(NEIGHBOUR, SNAP->neighbours->area);
        }
    }

    std::optional<CEdgeSnap::SSnap> CEdgeSnap::planSnap(const PHLWINDOW& window, const PHLMONITOR& monitor, const PHLWORKSPACE& workspace, eSnapSide side) const {
        const auto WORK_AREA = workspace->space()->workArea(true);
        const auto OPPOSITE  = oppositeHalf(side);
        const auto NEIGHBOURS =
            (OPPOSITE ? windowsSnappedTo(workspace, *OPPOSITE) : std::vector<PHLWINDOW>{}) | std::views::filter([&](const PHLWINDOW& other) { return other != window; }) |
            std::ranges::to<std::vector>();
        const SSnapMinWidths MIN_WIDTHS{
            .own      = minAreaWidth(window),
            .opposite = std::ranges::fold_left(NEIGHBOURS | std::views::transform(minAreaWidth), 0.0, std::ranges::max),
        };

        SSnap snap{.window = window, .monitor = monitor, .workspace = workspace, .side = side, .area = snappedArea(WORK_AREA, side, MIN_WIDTHS), .neighbours = std::nullopt};
        if (!NEIGHBOURS.empty())
            snap.neighbours = SNeighbours{
                .windows = NEIGHBOURS | std::ranges::to<std::vector<PHLWINDOWREF>>(),
                .area    = snappedArea(WORK_AREA, *OPPOSITE, {.own = MIN_WIDTHS.opposite, .opposite = MIN_WIDTHS.own}),
            };
        return snap;
    }

    std::vector<PHLWINDOW> CEdgeSnap::windowsSnappedTo(const PHLWORKSPACE& workspace, eSnapSide side) const {
        return m_snapped | std::views::filter([&](const auto& entry) {
                   const auto WINDOW = entry.first.lock();
                   return validMapped(WINDOW) && entry.second.side == side && WINDOW->m_workspace == workspace && WINDOW->layoutTarget()->position() == entry.second.snapped;
               }) |
            std::views::transform([](const auto& entry) { return entry.first.lock(); }) | std::ranges::to<std::vector>();
    }

    void CEdgeSnap::drawPreview(const Event::SRenderStageEvent& stage) {
        if (stage.stage != RENDER_PRE_WINDOW || !m_snap || !stage.context || stage.monitor != m_snap->monitor)
            return;

        auto& ctx = stage.context->get();
        if (ctx.m_data.currentWindow == m_snap->window)
            addSnapPreview(ctx, m_snap->area);
    }

    void CEdgeSnap::snapToHalf(const PHLWINDOW& window, const CBox& area, eSnapSide side) {
        const auto SIZE_BEFORE = window->layoutTarget()->position().size();
        std::erase_if(m_snapped, [](const auto& entry) { return entry.first.expired(); });
        m_snapped.insert_or_assign(PHLWINDOWREF{window}, SSnappedWindow{.snapped = placeInArea(window, area), .side = side, .sizeBefore = SIZE_BEFORE});
    }

    void CEdgeSnap::moveSnapped(const PHLWINDOW& window, const CBox& area) {
        if (const auto ENTRY = m_snapped.find(PHLWINDOWREF{window}); ENTRY != m_snapped.end())
            ENTRY->second.snapped = placeInArea(window, area);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
#include "TitleBar.hpp"

#include "FrameGeometry.hpp"
#include "PluginHandle.hpp"
#include "TitleBarPassElement.hpp"
#include "TopBarZone.hpp"

#include <hyprland/src/config/ConfigValue.hpp>
#include <hyprland/src/desktop/state/FocusState.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/WLSurface.hpp>
#include <hyprland/src/desktop/view/window/WindowPresentation.hpp>
#include <hyprland/src/helpers/time/Time.hpp>
#include <hyprland/src/ipc/s2/S2.hpp>
#include <hyprland/src/layout/LayoutManager.hpp>
#include <hyprland/src/layout/supplementary/DragController.hpp>
#include <hyprland/src/managers/SeatManager.hpp>
#include <hyprland/src/managers/eventLoop/EventLoopManager.hpp>
#include <hyprland/src/managers/fullscreen/FullscreenController.hpp>
#include <hyprland/src/plugins/PluginAPI.hpp>
#include <hyprland/src/protocols/XDGShell.hpp>
#include <hyprland/src/protocols/core/Compositor.hpp>
#include <hyprland/src/render/OpenGL.hpp>
#include <hyprland/src/render/Renderer.hpp>
#include <hyprland/src/render/decorations/DecorationPositioner.hpp>

#include <format>
#include <string>
#include <string_view>
#include <utility>

namespace Frame {
    namespace {
        // Hyprland's border decoration asks for priority 10000 (CHyprBorderDecoration.cpp); placed before it, the border wraps the lens with the window.
        constexpr uint32_t INSIDE_BORDER_PRIORITY = 10001;
        constexpr std::string_view OPENING_EVENT = "framebaropening";
    }

    CTitleBar::CTitleBar(PHLWINDOW target, PHLWINDOW bar) : IHyprWindowDecoration(target), m_target(target), m_bar(bar) {
        auto& events  = bar->backend().m_events;
        m_barMove     = events.moveRequest.listen([this] { moveTarget(); });
        m_barState    = events.stateRequest.listen([this](const auto& request) { requestTargetState(request); });
        m_barUnmap    = events.unmap.listen([this] { removeOnceBarIsGone(); });
        m_barDestroy  = events.destroy.listen([this] { removeOnceBarIsGone(); });

        if (const auto SURFACE = barSurface())
            m_barCommit = SURFACE->m_events.commit.listen([this] { damageEntire(); });
    }

    SDecorationPositioningInfo CTitleBar::getPositioningInfo() {
        return {
            .policy         = DECORATION_POSITION_STICKY,
            .edges          = DECORATION_EDGE_TOP,
            .priority       = INSIDE_BORDER_PRIORITY,
            .desiredExtents = {Vector2D{0.0, LENS_HEIGHT}, Vector2D{}},
            .reserved       = true,
        };
    }

    void CTitleBar::onPositioningReply(const SDecorationPositioningReply& reply) {
        m_assigned = reply.assignedGeometry;
        configureBar();
        publishOpening();
    }

    void CTitleBar::draw(Render::CRenderContext& ctx, PHLMONITOR, const float& alpha, const Render::SWindowRenderPresentation&) {
        const auto TARGET = m_target.lock();
        if (!validMapped(TARGET) || !barSurface())
            return;

        showOnMonitor(TARGET->m_monitor.lock());
        publishOpening();
        Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTitleBarPassElement>(dynamicPointerCast<CTitleBar>(self()), alpha));
    }

    eDecorationType CTitleBar::getDecorationType() {
        return DECORATION_CUSTOM;
    }

    void CTitleBar::updateWindow(PHLWINDOW) {
        damageEntire();
    }

    void CTitleBar::damageEntire() {
        g_pHyprRenderer->damageBox(globalBox());
    }

    bool CTitleBar::onInputOnDeco(eInputType type, const Vector2D& coordinates, std::any data) {
        if (type != INPUT_TYPE_BUTTON)
            return false;

        const auto* EVENT = std::any_cast<IPointer::SButtonEvent>(&data);
        if (!EVENT)
            return false;

        forwardButton(*EVENT, coordinates);
        return true;
    }

    eDecorationLayer CTitleBar::getDecorationLayer() {
        return DECORATION_LAYER_OVER;
    }

    uint64_t CTitleBar::getDecorationFlags() {
        return DECORATION_ALLOWS_MOUSE_INPUT | DECORATION_PART_OF_MAIN_WINDOW;
    }

    std::string CTitleBar::getDisplayName() {
        return "lavashell title bar";
    }

    PHLWINDOW CTitleBar::target() const {
        return m_target.lock();
    }

    PHLWINDOW CTitleBar::bar() const {
        return m_bar.lock();
    }

    bool CTitleBar::covers(const Vector2D& coordinates) {
        const auto SURFACE = barSurface();
        return SURFACE && globalBox().containsPoint(coordinates) && SURFACE->m_current.input.containsPoint(surfaceLocal(coordinates));
    }

    bool CTitleBar::holdsPointerFocus() const {
        const auto SURFACE = barSurface();
        return SURFACE && g_pSeatManager->m_state.pointerFocus.lock() == SURFACE;
    }

    void CTitleBar::pointAt(const Vector2D& coordinates) {
        const auto SURFACE = barSurface();
        if (!SURFACE)
            return;

        const auto LOCAL = surfaceLocal(coordinates);
        if (g_pSeatManager->m_state.pointerFocus.lock() != SURFACE)
            g_pSeatManager->setPointerFocus(SURFACE, LOCAL);
        else
            g_pSeatManager->sendPointerMotion(Time::millis(Time::steadyNow()), LOCAL);
        g_pSeatManager->sendPointerFrame();
    }

    void CTitleBar::reflectTargetMaximized() {
        const auto TARGET   = m_target.lock();
        const auto TOPLEVEL = barToplevel();
        if (!validMapped(TARGET) || !TOPLEVEL)
            return;

        TOPLEVEL->setMaximized(Fullscreen::controller()->isFullscreen(TARGET, Fullscreen::FSMODE_MAXIMIZED));
    }

    void CTitleBar::renderOnMonitor(Render::CRenderContext& ctx, float alpha) {
        static auto PBLUR   = CConfigValue<Config::BOOL>("decoration:blur:enabled");
        const auto  MONITOR = ctx.m_data.pMonitor.lock();
        const auto  SURFACE = barSurface();
        const auto  BAR     = m_bar.lock();
        if (!MONITOR || !SURFACE || !BAR || !SURFACE->m_current.texture)
            return;

        const auto GEOMETRY   = BAR->backend().geometry().box;
        CBox       surfaceBox = {boxOnMonitor(MONITOR).pos() - GEOMETRY.pos(), SURFACE->m_current.size};
        surfaceBox.scale(MONITOR->m_scale).round();

        Render::GL::CHyprOpenGLImpl::STextureRenderData drawing{};
        drawing.surface = SURFACE;
        drawing.a       = alpha;

        SP<Render::IFramebuffer> blurredBackdrop;
        if (const auto TARGET = m_target.lock(); *PBLUR && TARGET) {
            CRegion backdrop{surfaceBox};
            ctx.m_data.renderModif.applyToRegion(backdrop);
            backdrop.intersect(ctx.m_data.damage);
            blurredBackdrop = g_pHyprRenderer->blurMainFramebuffer(ctx, alpha, backdrop,
                                                                   {
                                                                       .patternBox            = surfaceBox,
                                                                       .owner                 = TARGET,
                                                                       .shape                 = std::nullopt,
                                                                       .workspacePresentation = TARGET->presentation().renderPresentation(),
                                                                   });

            drawing.blur                  = blurredBackdrop != nullptr;
            drawing.blurA                 = alpha;
            drawing.blurredBG             = blurredBackdrop ? blurredBackdrop->getTexture() : nullptr;
            drawing.blockBlurOptimization = true;
        }

        Render::GL::g_pHyprOpenGL->renderTexture(ctx, SURFACE->m_current.texture, surfaceBox, drawing);

        const auto NOW = Time::steadyNow();
        SURFACE->frame(NOW);
        SURFACE->presentFeedback(NOW, MONITOR);
    }

    CBox CTitleBar::boxOnMonitor(PHLMONITOR monitor) const {
        const auto TARGET = m_target.lock();
        if (!TARGET)
            return {};

        return globalBox().translate(-monitor->m_position).translate(TARGET->presentation().floatingOffset());
    }

    CBox CTitleBar::globalBox() const {
        const auto RESERVED = reservedBox();
        switch (opening()) {
            case eBarOpening::UPWARD: return {RESERVED.x, RESERVED.y + RESERVED.h - BAR_HEIGHT, RESERVED.w, BAR_HEIGHT};
            case eBarOpening::DOWNWARD: return {RESERVED.pos(), {RESERVED.w, BAR_HEIGHT}};
        }
        std::unreachable();
    }

    CBox CTitleBar::lensBox() const {
        const auto TARGET = m_target.lock();
        if (!validMapped(TARGET))
            return {};

        return CBox{m_assigned}.translate(g_pDecorationPositioner->getEdgeDefinedPoint(DECORATION_EDGE_TOP, TARGET));
    }

    CBox CTitleBar::reservedBox() const {
        const auto TARGET    = m_target.lock();
        auto       box       = lensBox();
        const auto WORKSPACE = TARGET ? TARGET->m_workspace : nullptr;
        if (WORKSPACE && !(TARGET->m_state & Desktop::View::WINDOW_STATE_PINNED))
            box.translate(WORKSPACE->m_renderOffset->value());

        return box;
    }

    eBarOpening CTitleBar::opening() const {
        const auto TARGET  = m_target.lock();
        const auto MONITOR = TARGET ? TARGET->m_monitor.lock() : nullptr;
        if (!MONITOR)
            return eBarOpening::UPWARD;

        const auto LENS = lensBox();
        return barOpeningWithRoom(LENS.y + LENS.h - freeAreaTop(MONITOR));
    }

    void CTitleBar::publishOpening() {
        const auto TARGET  = m_target.lock();
        const auto OPENING = opening();
        if (!validMapped(TARGET) || m_publishedOpening == OPENING)
            return;

        m_publishedOpening = OPENING;
        IPC::Socket2::sock()->postEvent({std::string{OPENING_EVENT}, std::format("{:x},{}", TARGET, barOpeningName(OPENING))});
    }

    SP<CWLSurfaceResource> CTitleBar::barSurface() const {
        const auto BAR = m_bar.lock();
        return BAR ? BAR->wlSurface()->resource() : nullptr;
    }

    SP<CXDGToplevelResource> CTitleBar::barToplevel() const {
        const auto SURFACE = barSurface();
        if (!SURFACE || !SURFACE->m_role || SURFACE->m_role->role() != SURFACE_ROLE_XDG_SHELL)
            return nullptr;

        const auto XDG = dynamicPointerCast<CXDGSurfaceRole>(SURFACE->m_role)->m_xdgSurface.lock();
        return XDG ? XDG->m_toplevel.lock() : nullptr;
    }

    Vector2D CTitleBar::surfaceLocal(const Vector2D& coordinates) const {
        const auto BAR = m_bar.lock();
        return coordinates - globalBox().pos() + (BAR ? BAR->backend().geometry().box.pos() : Vector2D{});
    }

    void CTitleBar::configureBar() {
        const auto BAR    = m_bar.lock();
        const auto TARGET = m_target.lock();
        if (!BAR || !TARGET || m_assigned.w <= 0)
            return;

        BAR->backend().configure(CBox{{}, {m_assigned.w, BAR_HEIGHT}}, TARGET->m_monitor.lock());
    }

    void CTitleBar::showOnMonitor(PHLMONITOR monitor) {
        const auto BAR     = m_bar.lock();
        const auto SURFACE = barSurface();
        if (!monitor || !BAR || !SURFACE || m_shownOn == monitor)
            return;

        if (const auto PREVIOUS = m_shownOn.lock())
            SURFACE->leave(PREVIOUS);

        SURFACE->enter(monitor);
        BAR->wlSurface()->sendScale(monitor->m_scale);
        BAR->wlSurface()->sendTransform(monitor->m_transform);
        m_shownOn = monitor;
    }

    void CTitleBar::moveTarget() {
        const auto TARGET = m_target.lock();
        if (!validMapped(TARGET) || g_layoutManager->dragController()->target())
            return;

        g_layoutManager->beginDragTarget(TARGET->layoutTarget(), MBIND_MOVE, std::nullopt, true);
    }

    void CTitleBar::requestTargetState(const Desktop::View::SBackendStateRequest& request) {
        const auto TARGET = m_target.lock();
        if (!validMapped(TARGET))
            return;

        // Hyprland's backend reports any maximize request as a toggle of the requesting window's
        // own state, and the bar's window is never maximized, so only its presence carries meaning.
        const auto MAXIMIZED = request.maximized.transform([&TARGET](bool) { return !Fullscreen::controller()->isFullscreen(TARGET, Fullscreen::FSMODE_MAXIMIZED); });

        TARGET->requestClientFullscreen({
            .fullscreen        = request.fullscreen,
            .maximized         = MAXIMIZED,
            .fullscreenMonitor = std::nullopt,
            .origin            = Desktop::View::SClientFullscreenRequest::ORIGIN_FOREIGN_TOPLEVEL,
        });
    }

    void CTitleBar::forwardButton(const IPointer::SButtonEvent& event, const Vector2D& coordinates) {
        const auto TARGET = m_target.lock();
        if (TARGET && event.state == WL_POINTER_BUTTON_STATE_PRESSED) {
            if (Desktop::focusState()->window() != TARGET)
                Desktop::focusState()->fullWindowFocus(TARGET, Desktop::FOCUS_REASON_CLICK);
            if (TARGET->isFloating())
                Desktop::windowState()->raise(TARGET);
        }

        pointAt(coordinates);
        g_pSeatManager->sendPointerButton(event.timeMs, event.button, event.state);
        g_pSeatManager->sendPointerFrame();
    }

    void CTitleBar::removeOnceBarIsGone() {
        g_pEventLoopManager->doLater([decoration = WP<IHyprWindowDecoration>{self()}] {
            if (const auto DECORATION = decoration.lock())
                HyprlandAPI::removeWindowDecoration(g_handle, DECORATION.get());
        });
    }
}

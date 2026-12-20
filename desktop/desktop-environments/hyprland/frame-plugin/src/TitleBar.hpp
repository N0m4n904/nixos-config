// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "BarOpening.hpp"
#include "WindowPlacements.hpp"

#include <hyprland/src/desktop/view/window/Window.hpp>
#include <hyprland/src/devices/IPointer.hpp>
#include <hyprland/src/helpers/signal/Signal.hpp>
#include <hyprland/src/render/decorations/IHyprWindowDecoration.hpp>

#include <optional>

class CXDGToplevelResource;

namespace Frame {
    class CTitleBar : public IHyprWindowDecoration {
      public:
        CTitleBar(PHLWINDOW target, PHLWINDOW bar, CWindowPlacements& placements);

        SDecorationPositioningInfo getPositioningInfo() override;
        void                       onPositioningReply(const SDecorationPositioningReply& reply) override;
        void                       draw(Render::CRenderContext& ctx, PHLMONITOR monitor, const float& alpha, const Render::SWindowRenderPresentation& presentation) override;
        eDecorationType            getDecorationType() override;
        void                       updateWindow(PHLWINDOW window) override;
        void                       damageEntire() override;
        bool                       onInputOnDeco(eInputType type, const Vector2D& coordinates, std::any data) override;
        eDecorationLayer           getDecorationLayer() override;
        uint64_t                   getDecorationFlags() override;
        std::string                getDisplayName() override;

        PHLWINDOW                  target() const;
        PHLWINDOW                  bar() const;
        bool                       covers(const Vector2D& coordinates);
        bool                       holdsPointerFocus() const;
        void                       pointAt(const Vector2D& coordinates);
        void                       reflectTargetMaximized();
        void                       renderOnMonitor(Render::CRenderContext& ctx, float alpha);
        CBox                       boxOnMonitor(PHLMONITOR monitor) const;

      private:
        CBox                   lensBox() const;
        CBox                   reservedBox() const;
        eBarOpening            opening() const;
        void                   publishOpening();
        CBox                   globalBox() const;
        SP<CWLSurfaceResource> barSurface() const;
        SP<CXDGToplevelResource> barToplevel() const;
        Vector2D               surfaceLocal(const Vector2D& coordinates) const;
        void                   configureBar();
        void                   showOnMonitor(PHLMONITOR monitor);
        void                   moveTarget();
        void                   requestTargetState(const Desktop::View::SBackendStateRequest& request);
        void                   forwardButton(const IPointer::SButtonEvent& event, const Vector2D& coordinates);
        void                   removeOnceBarIsGone();

        PHLWINDOWREF           m_target;
        PHLWINDOWREF           m_bar;
        CWindowPlacements&     m_placements;
        PHLMONITORREF          m_shownOn;
        CBox                   m_assigned;
        std::optional<eBarOpening> m_publishedOpening;

        CHyprSignalListener    m_barCommit;
        CHyprSignalListener    m_barMove;
        CHyprSignalListener    m_barState;
        CHyprSignalListener    m_barUnmap;
        CHyprSignalListener    m_barDestroy;
    };
}

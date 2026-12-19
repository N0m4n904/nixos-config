// SPDX-License-Identifier: GPL-3.0-only
#include "SnapPreview.hpp"

#include <hyprland/src/config/ConfigValue.hpp>
#include <hyprland/src/output/Monitor.hpp>
#include <hyprland/src/render/Renderer.hpp>
#include <hyprland/src/render/pass/BorderPassElement.hpp>
#include <hyprland/src/render/pass/RectPassElement.hpp>

namespace Frame {
    namespace {
        // Product choices from the approved draft: a light glass fill inside a 2 px light outline with 10 px corners.
        const CHyprColor GLASS_FILL{217 / 255.F, 232 / 255.F, 243 / 255.F, 0.18F};
        const CHyprColor GLASS_OUTLINE{217 / 255.F, 232 / 255.F, 243 / 255.F, 0.75F};
        constexpr double OUTLINE_WIDTH  = 2;
        constexpr double CORNER_RADIUS  = 10;
    }

    void addSnapPreview(Render::CRenderContext& ctx, const CBox& area) {
        static auto PBLUR   = CConfigValue<Config::BOOL>("decoration:blur:enabled");
        const auto  MONITOR = ctx.m_data.pMonitor.lock();
        if (!MONITOR)
            return;

        const auto SCALE   = MONITOR->m_scale;
        const auto BOX     = CBox{area}.translate(-MONITOR->m_position).scale(SCALE).round();
        const auto OUTLINE = std::round(OUTLINE_WIDTH * SCALE);
        const auto ROUND   = std::round(CORNER_RADIUS * SCALE);

        CRectPassElement::SRectData fill;
        fill.box   = BOX;
        fill.color = GLASS_FILL;
        fill.round = sc<int>(ROUND);
        fill.blur  = *PBLUR;
        Render::IHyprRenderer::addPassElement(ctx, makeUnique<CRectPassElement>(fill));

        CBorderPassElement::SBorderData outline;
        outline.box        = CBox{BOX}.expand(-OUTLINE);
        outline.grad1      = GLASS_OUTLINE;
        outline.round      = sc<int>(ROUND - OUTLINE);
        outline.outerRound = sc<int>(ROUND);
        outline.borderSize = sc<int>(OUTLINE);
        Render::IHyprRenderer::addPassElement(ctx, makeUnique<CBorderPassElement>(outline));
    }
}

// SPDX-License-Identifier: GPL-3.0-only
#include "TitleBarPassElement.hpp"

#include "TitleBar.hpp"

#include <hyprland/src/config/ConfigValue.hpp>
#include <hyprland/src/render/Renderer.hpp>

namespace Frame {
    CTitleBarPassElement::CTitleBarPassElement(WP<CTitleBar> bar, float alpha) : m_bar(std::move(bar)), m_alpha(alpha) {}

    std::vector<UP<IPassElement>> CTitleBarPassElement::draw(Render::CRenderContext& ctx) {
        if (const auto BAR = m_bar.lock())
            BAR->renderOnMonitor(ctx, m_alpha);
        return {};
    }

    bool CTitleBarPassElement::needsLiveBlur(Render::CRenderContext&) {
        static auto PBLUR = CConfigValue<Config::BOOL>("decoration:blur:enabled");
        return *PBLUR;
    }

    bool CTitleBarPassElement::needsPrecomputeBlur(Render::CRenderContext&) {
        return false;
    }

    std::optional<CBox> CTitleBarPassElement::boundingBox(Render::CRenderContext& ctx) {
        const auto BAR     = m_bar.lock();
        const auto MONITOR = ctx.m_data.pMonitor.lock();
        if (!BAR || !MONITOR)
            return std::nullopt;

        return BAR->boxOnMonitor(MONITOR);
    }

    const char* CTitleBarPassElement::passName() {
        return "CTitleBarPassElement";
    }

    ePassElementType CTitleBarPassElement::type() {
        return EK_CUSTOM;
    }
}

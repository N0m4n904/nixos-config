// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <hyprland/src/render/pass/PassElement.hpp>

namespace Frame {
    class CTitleBar;

    class CTitleBarPassElement : public IPassElement {
      public:
        CTitleBarPassElement(WP<CTitleBar> bar, float alpha);

        std::vector<UP<IPassElement>> draw(Render::CRenderContext& ctx) override;
        bool                          needsLiveBlur(Render::CRenderContext& ctx) override;
        bool                          needsPrecomputeBlur(Render::CRenderContext& ctx) override;
        std::optional<CBox>           boundingBox(Render::CRenderContext& ctx) override;
        const char*                   passName() override;
        ePassElementType              type() override;

      private:
        WP<CTitleBar> m_bar;
        float         m_alpha;
    };
}

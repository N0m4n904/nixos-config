// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "TitleBar.hpp"

#include <vector>

namespace Frame {
    bool isTitleBar(const Desktop::View::CWindow& window);

    class CTitleBars {
      public:
        explicit CTitleBars(CWindowPlacements& placements);

        void          adopt(PHLWINDOW bar);
        void          adoptMappedBars();
        SP<CTitleBar> barAt(const Vector2D& coordinates) const;
        bool          holdPointerFocus() const;

      private:
        void                       reflectActive(PHLWINDOW active);
        void                       reflectMaximized(PHLWINDOW window);

        CWindowPlacements&         m_placements;
        std::vector<WP<CTitleBar>> m_adopted;
        CHyprSignalListener        m_activation;
        CHyprSignalListener        m_placementChanged;
    };
}

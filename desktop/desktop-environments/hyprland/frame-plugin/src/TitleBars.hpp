// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "TitleBar.hpp"

#include <vector>

namespace Frame {
    class CTitleBars {
      public:
        CTitleBars();

        void          adopt(PHLWINDOW bar);
        SP<CTitleBar> barAt(const Vector2D& coordinates) const;
        bool          holdPointerFocus() const;

      private:
        void                       reflectActive(PHLWINDOW active);
        void                       reflectMaximized(PHLWINDOW window);

        std::vector<WP<CTitleBar>> m_adopted;
        CHyprSignalListener        m_activation;
        CHyprSignalListener        m_fullscreen;
    };
}

// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "WindowPlacements.hpp"

namespace Frame {
    // Placed windows lie edge to edge, where a shadow would fall onto the neighbour.
    class CWindowShadows {
      public:
        explicit CWindowShadows(CWindowPlacements& placements);
        ~CWindowShadows();

        CWindowShadows(const CWindowShadows&)            = delete;
        CWindowShadows& operator=(const CWindowShadows&) = delete;

      private:
        void                     reflect(const PHLWINDOW& window) const;

        const CWindowPlacements& m_placements;
        CHyprSignalListener      m_placementChanged;
    };
}

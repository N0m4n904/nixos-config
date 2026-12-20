// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "WindowPlacements.hpp"

#include <hyprland/src/ipc/s1/S1.hpp>

namespace Frame {
    class CPlacementReport {
      public:
        explicit CPlacementReport(CWindowPlacements& placements);
        ~CPlacementReport();

        CPlacementReport(const CPlacementReport&)            = delete;
        CPlacementReport& operator=(const CPlacementReport&) = delete;

      private:
        void                       publish(const PHLWINDOW& window) const;
        IPC::Socket1::SResponse    describe(const IPC::Socket1::SRequest& request) const;

        const CWindowPlacements&   m_placements;
        SP<IPC::Socket1::SCommand> m_query;
        CHyprSignalListener        m_changed;
    };
}

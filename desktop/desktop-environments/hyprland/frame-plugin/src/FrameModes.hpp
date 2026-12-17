// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include "DecorationRequests.hpp"
#include "FrameMode.hpp"

#include <hyprland/src/desktop/DesktopTypes.hpp>
#include <hyprland/src/desktop/rule/windowRule/WindowRuleEffectContainer.hpp>
#include <hyprland/src/ipc/s1/S1.hpp>

#include <utility>
#include <vector>

namespace Frame {
    class CFrameModes {
      public:
        explicit CFrameModes(CDecorationRequests& requests);
        ~CFrameModes();

        CFrameModes(const CFrameModes&)            = delete;
        CFrameModes& operator=(const CFrameModes&) = delete;

      private:
        using RuleKey = Desktop::Rule::CWindowRuleEffectContainer::storageType;

        void                                             reflect(const PHLWINDOW& window);
        void                                             reflectSurface(const SP<CWLSurfaceResource>& surface);
        void                                             forget(const PHLWINDOW& window);
        eFrameMode                                       modeOf(const PHLWINDOW& window) const;
        std::optional<eFrameMode>                        ruledModeOf(const PHLWINDOW& window) const;
        IPC::Socket1::SResponse                          describe(const IPC::Socket1::SRequest& request) const;

        const CDecorationRequests&                       m_requests;
        const RuleKey                                    m_ruleKey;
        std::vector<std::pair<PHLWINDOWREF, eFrameMode>> m_published;
        SP<IPC::Socket1::SCommand>                       m_query;
        CHyprSignalListener                              m_requestChanged;
        CHyprSignalListener                              m_rulesUpdated;
        CHyprSignalListener                              m_closed;
    };
}

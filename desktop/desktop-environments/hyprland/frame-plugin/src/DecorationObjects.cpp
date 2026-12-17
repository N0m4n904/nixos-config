// SPDX-License-Identifier: GPL-3.0-only
#include "DecorationObjects.hpp"

namespace Frame {
    namespace {
        // Hyprland keeps its decoration objects in private members without an accessor. Naming a
        // private member in an explicit instantiation is exempt from access checking ([temp.spec.general]),
        // which hands the member pointer out through the friend function below.
        template <typename Tag>
        struct SMemberOf;

        template <typename Tag, typename SMemberOf<Tag>::Type MEMBER>
        struct SExposedMember {
            friend typename SMemberOf<Tag>::Type memberPointer(Tag) {
                return MEMBER;
            }
        };

        struct SXdgDecorations {};
        struct SKdeDecorations {};

        template <>
        struct SMemberOf<SXdgDecorations> {
            using Type = std::unordered_map<wl_resource*, UP<CXDGDecoration>> CXDGDecorationProtocol::*;
        };

        template <>
        struct SMemberOf<SKdeDecorations> {
            using Type = std::vector<UP<CServerDecorationKDE>> CServerDecorationKDEProtocol::*;
        };

        SMemberOf<SXdgDecorations>::Type memberPointer(SXdgDecorations);
        SMemberOf<SKdeDecorations>::Type memberPointer(SKdeDecorations);

        template struct SExposedMember<SXdgDecorations, &CXDGDecorationProtocol::m_decorations>;
        template struct SExposedMember<SKdeDecorations, &CServerDecorationKDEProtocol::m_decos>;
    }

    const std::unordered_map<wl_resource*, UP<CXDGDecoration>>& xdgDecorationObjects() {
        return PROTO::xdgDecoration.get()->*memberPointer(SXdgDecorations{});
    }

    const std::vector<UP<CServerDecorationKDE>>& kdeDecorationObjects() {
        return PROTO::serverDecorationKDE.get()->*memberPointer(SKdeDecorations{});
    }
}

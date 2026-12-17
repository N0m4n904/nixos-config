// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <hyprland/src/protocols/ServerDecorationKDE.hpp>
#include <hyprland/src/protocols/XDGDecoration.hpp>

#include <unordered_map>
#include <vector>

namespace Frame {
    const std::unordered_map<wl_resource*, UP<CXDGDecoration>>& xdgDecorationObjects();
    const std::vector<UP<CServerDecorationKDE>>&                kdeDecorationObjects();
}

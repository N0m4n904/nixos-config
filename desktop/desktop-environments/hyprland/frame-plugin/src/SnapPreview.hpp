// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <hyprland/src/helpers/math/Math.hpp>

namespace Render {
    class CRenderContext;
}

namespace Frame {
    void addSnapPreview(Render::CRenderContext& ctx, const CBox& area);
}

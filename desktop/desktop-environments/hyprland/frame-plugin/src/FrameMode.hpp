// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <cstdint>
#include <optional>
#include <string_view>

namespace Frame {
    enum class eFrameMode : uint8_t {
        LENS,
        GRIP,
        NONE,
    };

    enum class eDecorationRequest : uint8_t {
        SERVER_SIDE,
        CLIENT_SIDE,
    };

    std::optional<eFrameMode> parseFrameMode(std::string_view text);
    std::string_view          frameModeName(eFrameMode mode);
    eFrameMode                frameModeRequested(std::optional<eDecorationRequest> request);
}

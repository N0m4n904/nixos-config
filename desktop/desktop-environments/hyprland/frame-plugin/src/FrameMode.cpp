// SPDX-License-Identifier: GPL-3.0-only
#include "FrameMode.hpp"

#include <algorithm>
#include <array>
#include <utility>

namespace Frame {
    namespace {
        constexpr std::array<std::pair<eFrameMode, std::string_view>, 3> NAMES{{
            {eFrameMode::LENS, "lens"},
            {eFrameMode::GRIP, "grip"},
            {eFrameMode::NONE, "none"},
        }};
    }

    std::optional<eFrameMode> parseFrameMode(std::string_view text) {
        const auto FOUND = std::ranges::find(NAMES, text, &std::pair<eFrameMode, std::string_view>::second);
        return FOUND == NAMES.end() ? std::nullopt : std::optional{FOUND->first};
    }

    std::string_view frameModeName(eFrameMode mode) {
        return std::ranges::find(NAMES, mode, &std::pair<eFrameMode, std::string_view>::first)->second;
    }

    eFrameMode frameModeRequested(std::optional<eDecorationRequest> request) {
        return request == eDecorationRequest::SERVER_SIDE ? eFrameMode::LENS : eFrameMode::NONE;
    }
}

// SPDX-License-Identifier: GPL-3.0-only
#include "../src/FrameMode.hpp"

#include <cstdlib>
#include <print>
#include <string_view>

namespace {
    bool expect(bool holds, std::string_view fact) {
        if (!holds)
            std::println(stderr, "failed: {}", fact);
        return holds;
    }
}

int main() {
    using namespace Frame;

    const bool ALL_HOLD = expect(parseFrameMode("lens") == eFrameMode::LENS, "lens reads as the lens") &&
        expect(parseFrameMode("grip") == eFrameMode::GRIP, "grip reads as the grip") &&
        expect(parseFrameMode("none") == eFrameMode::NONE, "none reads as no frame") &&
        expect(!parseFrameMode("Grip"), "a mode in other case is refused") &&
        expect(!parseFrameMode("grip "), "trailing text is refused") &&
        expect(!parseFrameMode(""), "an empty mode is refused") &&
        expect(frameModeName(eFrameMode::GRIP) == "grip", "a mode is named as a rule spells it") &&
        expect(frameModeRequested(eDecorationRequest::SERVER_SIDE) == eFrameMode::LENS, "an app asking to be decorated gets the lens") &&
        expect(frameModeRequested(eDecorationRequest::CLIENT_SIDE) == eFrameMode::NONE, "an app decorating itself gets no frame") &&
        expect(frameModeRequested(std::nullopt) == eFrameMode::NONE, "an app asking nothing decorates itself and gets no frame");

    return ALL_HOLD ? EXIT_SUCCESS : EXIT_FAILURE;
}

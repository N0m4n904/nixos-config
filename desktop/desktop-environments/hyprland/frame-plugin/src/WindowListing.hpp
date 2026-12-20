// SPDX-License-Identifier: GPL-3.0-only
#pragma once

#include <hyprland/src/ipc/s1/S1.hpp>

#include <glaze/glaze.hpp>

#include <format>
#include <iterator>
#include <string>
#include <vector>

namespace Frame {
    template <class WindowFact>
    IPC::Socket1::SResponse describeWindows(const IPC::Socket1::SRequest& request, const std::vector<WindowFact>& facts) {
        std::string answer;
        if (request.format != IPC::Socket1::FORMAT_JSON) {
            for (const auto& [address, fact] : facts)
                std::format_to(std::back_inserter(answer), "{} {}\n", address, fact);
            return answer;
        }

        if (const auto ERROR = glz::write_json(facts, answer))
            return std::format("error: the window list could not be written: {}", glz::format_error(ERROR, answer));
        return answer;
    }
}

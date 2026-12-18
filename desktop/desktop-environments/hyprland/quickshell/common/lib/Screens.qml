pragma Singleton

import QtQuick
import Quickshell

Singleton {
    // The screen hyprland-shell draws its bar on, where the panels its buttons open
    // appear. Injected by the Nix module and matched against the connector name or
    // any part of the monitor's model, so it survives the connectors being renumbered
    // when cables move ports. Empty means every screen.
    readonly property string barScreen: Quickshell.env("QS_BAR_SCREEN") ?? ""

    readonly property var barScreens: screensMatching(barScreen)

    function screensMatching(selector) {
        if (selector === "")
            return Quickshell.screens;

        return [...Quickshell.screens].filter(screen => screen.name === selector || (screen.model ?? "").includes(selector));
    }
}

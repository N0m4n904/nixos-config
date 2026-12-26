# SPDX-License-Identifier: GPL-3.0-only
# Hyprland's socket tells about added and removed monitors only, not about ones
# that change their size: a monitor plugged in while another console is shown
# has none until its own console is back. Lua hears of every change, so each
# Hyprland configuration passes it on as a custom event for hyprland-lavashell.
rec {
  event = "monitor-layout-changed";
  announcement = ''
    hl.on("monitor.layout_changed", function()
      hl.dispatch(hl.dsp.event("${event}"))
    end)
  '';
}

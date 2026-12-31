# SPDX-License-Identifier: GPL-3.0-only
# The volume keys only tell hyprland-shell that they were pressed, as it knows
# whether the volume of the default output belongs to the computer or the GoXLR.
# foundrix binds them to wpctl, so those bindings are taken away first.
rec {
  events = {
    raise = "volume-raise";
    lower = "volume-lower";
    mute = "volume-mute";
  };
  bindings = ''
    for key, binding in pairs({
      XF86AudioRaiseVolume = { event = "${events.raise}", repeating = true },
      XF86AudioLowerVolume = { event = "${events.lower}", repeating = true },
      XF86AudioMute = { event = "${events.mute}", repeating = false },
    }) do
      hl.unbind(key)
      hl.bind(key, hl.dsp.event(binding.event), { repeating = binding.repeating })
    end
  '';
}

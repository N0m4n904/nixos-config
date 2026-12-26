# Lets the touchpads of a Steam Controller move the mouse while Steam runs.
#
# Without Steam the controller itself acts as a mouse. Steam takes that over and
# sends the pointer movement through XTEST instead, which not every Wayland
# compositor passes on to its pointer. extest answers those calls with a virtual
# mouse in the kernel.
{
  lib,
  options,
  pkgs,
  ...
}:

let
  # gamescope handles XTEST itself. extest is also unsafe there: it aborts the
  # program it is loaded into when it finds no Wayland display.
  onDesktopOnly = ''
    if [ -n "''${WAYLAND_DISPLAY-}" ] && [ -z "''${GAMESCOPE_WAYLAND_DISPLAY-}" ]; then
      export LD_PRELOAD="${lib.getLib pkgs.extest}/lib/libextest.so''${LD_PRELOAD:+:$LD_PRELOAD}"
    fi
  '';

  withTouchpadMouse =
    steam:
    steam.override (previous: {
      extraProfile = (previous.extraProfile or "") + onDesktopOnly;
    });
in
{
  foundrix = {
    components.steam.package = withTouchpadMouse options.foundrix.components.steam.package.default;

    # Game Mode has a Steam package of its own, and also starts that one on the
    # desktop after the way back.
    config.gamescope-session.steamPackage = withTouchpadMouse options.foundrix.config.gamescope-session.steamPackage.default;
  };
}

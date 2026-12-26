# SPDX-License-Identifier: GPL-3.0-only
# The wallpaper is chosen in the running session, from the desktop's menu or
# from Files, and kept outside this configuration, so it survives rebuilds.
# hyprland-desktop saves and draws it; the shell, the lock screen and the
# greeter read the same picture through the environment below.
{
  applyHomeManagerShared,
  config,
  lib,
  pkgs,
  ...
}:

let
  directory = "/var/lib/hyprland-wallpaper";
  portalName = "hyprland-desktop";
  wallpaperPortal = "org.freedesktop.impl.portal.Wallpaper";

  # Makes "Set as Background…" in Files reach hyprland-desktop.
  portal = pkgs.linkFarm "hyprland-desktop-portal" {
    "share/xdg-desktop-portal/portals/${portalName}.portal" =
      (pkgs.formats.ini { }).generate "${portalName}.portal"
        {
          portal = {
            DBusName = "org.freedesktop.impl.portal.desktop.hyprland_desktop";
            Interfaces = wallpaperPortal;
          };
        };
  };
in
{
  options.hyprlandWallpaper.environment = lib.mkOption {
    type = lib.types.attrsOf lib.types.str;
    readOnly = true;
    description = "Variables that tell the programs of the session where the wallpaper is.";
  };

  config = {
    hyprlandWallpaper.environment = {
      # Shown until a wallpaper is chosen: one of those Hyprland ships.
      HYPRLAND_WALLPAPER_DEFAULT = "${config.programs.hyprland.package}/share/hypr/wall0.png";
      HYPRLAND_WALLPAPER_CHOSEN = "${directory}/chosen";
    };

    # Outside the home directory, because the greeter shows the wallpaper under
    # an account of its own, which cannot read the home directory.
    systemd.tmpfiles.settings.hyprland-wallpaper.${directory}.d = {
      user = config.hyprlandGreeter.user;
      group = "users";
      mode = "0755";
    };

    xdg.portal.config.hyprland.${wallpaperPortal} = [ portalName ];

    home-manager = applyHomeManagerShared {
      xdg.portal.extraPortals = [ portal ];
    };
  };
}

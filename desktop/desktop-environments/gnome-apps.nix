# SPDX-License-Identifier: GPL-3.0-only
# The GNOME apps every desktop session here runs - Nautilus, GNOME Terminal and the
# libadwaita apps - with their dark theme, their settings and what Nautilus calls on.
{
  applyHomeManagerShared,
  foundrixModules,
  pkgs,
  ...
}:
{
  imports = [ foundrixModules.config.graphics.themes.adwaita-dark ];

  xdg.mime.defaultApplications."inode/directory" = "org.gnome.Nautilus.desktop";

  environment.systemPackages = [
    pkgs.glycin-thumbnailer
    pkgs.gst-thumbnailers
  ];
  services.gnome.sushi.enable = true;

  home-manager = applyHomeManagerShared {
    dconf.settings = {
      "org/gnome/desktop/wm/preferences" = {
        button-layout = "appmenu:minimize,maximize,close";
      };
      "org/gnome/terminal/legacy" = {
        new-terminal-mode = "tab";
      };
      "org/gnome/terminal/legacy/profiles:/:b1dcc9dd-5262-4d8d-a863-c897e6d979b9" = {
        background-color = "rgb(0,0,0)";
        bold-is-bright-color = false;
        cursor-background-color = "rgb(255,255,255)";
        cursor-colors-set = false;
        cursor-foreground-color = "rgb(255,255,255)";
        default-size-columns = 150;
        foreground-color = "rgb(255,255,255)";
        use-theme-colors = false;
        visible-name = "Main";
      };
    };
  };
}

{
  foundrixModules,
  pkgs,
  pkgsUnstable,
  ...
}:

{
  imports = [
    ./dconf.nix
    ../../../modules/overlays/gnome-extension-pip-on-top.nix
    foundrixModules.components.desktop-environments.gnome
    ../gnome-apps.nix
  ];

  device.crossCompile = false;

  foundrix.components.desktop-environments.gnome = {
    extensions = with pkgs.gnomeExtensions; [
      caffeine
      clipboard-indicator
      dash-to-dock
      desktop-icons-ng-ding
      pip-on-top
      spotify-controls
      transparent-top-bar-adjustable-transparency
      user-themes
      vitals
      window-is-ready-remover
      hide-top-bar
      pkgsUnstable.gnomeExtensions.openlogi-companion
    ];
  };
}

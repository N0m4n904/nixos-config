# SPDX-License-Identifier: GPL-3.0-only
{
  lib,
  hyprlandPlugins,
  meson,
  ninja,
}:

hyprlandPlugins.mkHyprlandPlugin {
  pluginName = "hyprland-frame";
  version = "0.1";

  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./meson.build
      ./meson.options
      ./src
      ./tests
    ];
  };

  nativeBuildInputs = [
    meson
    ninja
  ];

  mesonFlags =
    let
      geometry = import ../frame-geometry.nix;
    in
    [
      (lib.mesonOption "frame_app_id" (import ../frame-app-id.nix))
      (lib.mesonOption "lens_height" (toString geometry.lensHeight))
      (lib.mesonOption "bar_height" (toString geometry.barHeight))
    ];

  doCheck = true;

  meta = {
    description = "Draws the lavashell title bars of hyprland-frame as window decorations";
    license = lib.licenses.gpl3Only;
  };
}

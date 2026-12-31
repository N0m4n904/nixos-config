# SPDX-License-Identifier: GPL-3.0-only
{
  lib,
  pkgs,
  craneLib,
  lavashellSource,
  formats,
  runCommandLocal,
  pkg-config,
  fontconfig,
  wayland,
  libxkbcommon,
  vulkan-loader,
  libpulseaudio,
  linux-pam,
  hyprland-protocols,
  wrapGAppsNoGuiHook,
  glib,
  gsettings-desktop-schemas,
}:

let
  cargoToml = lib.importTOML ./Cargo.toml;
  cargoLock = lib.importTOML ./Cargo.lock;
  lavashellDependency = cargoToml.workspace.dependencies.lavashell;

  # Cargo and Nix have to build against the same lavashell: Cargo resolves the
  # crates from the revision in Cargo.toml, Nix supplies their sources and
  # build-time assets from the flake input.
  sameLavashell = lib.assertMsg (lavashellSource.rev == lavashellDependency.rev) ''
    Cargo.toml pins lavashell ${lavashellDependency.rev}, the flake input is at ${lavashellSource.rev}.
  '';

  lockedSource = "git+${lavashellDependency.git}?rev=${lavashellDependency.rev}#${lavashellDependency.rev}";
  fromLavashell = locked: locked.source or null == lockedSource;

  # lavashell's build scripts read the crates beside their own through the
  # workspace above them (Workspace::find_above in its lavashell-build-script),
  # which crane's per-crate git vendoring would take away. Its crates are handed
  # to Cargo as one directory source instead, still inside their workspace;
  # Cargo reads such a crate only with a .cargo-checksum.json, and an empty one
  # makes it use the files as they are.
  lavashellWorkspace = runCommandLocal "lavashell-workspace" { } ''
    cp -r --no-preserve=mode ${lavashellSource} $out
    for crate in $out/crates/*/; do
      echo '{"files":{},"package":null}' > "$crate.cargo-checksum.json"
    done
  '';
  lavashellSourceReplacement = (formats.toml { }).generate "lavashell-source.toml" {
    source.lavashell = {
      inherit (lavashellDependency) git rev;
      replace-with = "lavashell-workspace";
    };
    source.lavashell-workspace.directory = "${lavashellWorkspace}/crates";
  };
  registryVendor = craneLib.vendorCargoDeps {
    cargoLockParsed = cargoLock // {
      package = lib.filter (locked: !fromLavashell locked) cargoLock.package;
    };
  };
  # Both are tables of `source` with different keys. They are joined as text,
  # because reading crane's generated file back into Nix would import from a
  # derivation.
  cargoVendorDir = runCommandLocal "hyprland-lavashell-vendor" { } ''
    mkdir $out
    cat ${registryVendor}/config.toml ${lavashellSourceReplacement} > $out/config.toml
  '';

  lavashellAssets = import "${lavashellSource}/nix/assets.nix" { inherit pkgs; };

  common = {
    pname = "hyprland-lavashell";
    inherit (cargoToml.workspace.package) version;
    src = lib.fileset.toSource {
      root = ./.;
      fileset = lib.fileset.unions [
        ./Cargo.toml
        ./Cargo.lock
        ./crates
      ];
    };
    inherit cargoVendorDir;
    strictDeps = true;
    nativeBuildInputs = [ pkg-config ];
    buildInputs = [
      fontconfig
      wayland
      libxkbcommon
      vulkan-loader
      libpulseaudio
      linux-pam
    ];
    env =
      let
        frameGeometry = import ../frame-geometry.nix;
        volumeEvents = (import ../volume-keys.nix).events;
      in
      removeAttrs lavashellAssets.environment [ "LAVASHELL_EXAMPLE_NODE_MODULES" ]
      // {
        LAVASHELL_HYPRLAND_PROTOCOLS = "${hyprland-protocols}";
        HYPRLAND_FRAME_APP_ID = import ../frame-app-id.nix;
        HYPRLAND_OVERVIEW_EVENT = import ../overview-event.nix;
        HYPRLAND_MONITOR_LAYOUT_EVENT = (import ../monitor-layout-event.nix).event;
        HYPRLAND_VOLUME_RAISE_EVENT = volumeEvents.raise;
        HYPRLAND_VOLUME_LOWER_EVENT = volumeEvents.lower;
        HYPRLAND_VOLUME_MUTE_EVENT = volumeEvents.mute;
        HYPRLAND_FRAME_LENS_HEIGHT = toString frameGeometry.lensHeight;
        HYPRLAND_FRAME_BAR_HEIGHT = toString frameGeometry.barHeight;
      };
  };

  cargoArtifacts = craneLib.buildDepsOnly common;
in
assert sameLavashell;
craneLib.buildPackage (
  common
  // {
    inherit cargoArtifacts;
    doCheck = false;

    # freedesktop-icons reads the icon theme by running
    # "gsettings get org.gnome.desktop.interface icon-theme".
    nativeBuildInputs = common.nativeBuildInputs ++ [
      wrapGAppsNoGuiHook
      glib
    ];
    buildInputs = common.buildInputs ++ [ gsettings-desktop-schemas ];
    preFixup = ''
      gappsWrapperArgs+=(--prefix PATH : ${lib.makeBinPath [ glib ]})
    '';

    passthru.buildEnvironment = common.env;
    passthru.clippy = craneLib.cargoClippy (
      common
      // {
        inherit cargoArtifacts;
        cargoClippyExtraArgs = "--all-targets -- --deny warnings";
      }
    );
    meta = {
      description = "Window frames and shell of the Hyprland session, drawn with lavashell";
      license = lib.licenses.gpl3Only;
      platforms = [ "x86_64-linux" ];
    };
  }
)

{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-26.11";
    nixpkgs-unstable.url = "github:NixOS/nixpkgs/nixos-unstable";
    foundrix = {
      url = "git+https://codeberg.org/xdevs23/foundrix";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.nixpkgs-unstable.follows = "nixpkgs-unstable";
      inputs.nixpkgs-stable.follows = "nixpkgs";
      inputs.home-manager.follows = "home-manager";
    };
    nixos-hardware = {
      url = "github:NixOS/nixos-hardware/master";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    zen-browser = {
      url = "github:0xc000022070/zen-browser-flake/beta";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        home-manager.follows = "home-manager";
      };
    };
    home-manager = {
      url = "github:nix-community/home-manager/release-26.11";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    led-matrix-monitoring = {
      url = "github:MidnightJava/led-matrix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    joycon-colors = {
      url = "git+https://gitlab.com/N0m4n904/joy-con-color-change";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    xos-ci = {
      url = "github:halogenOS/ci/romboss";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    ammaster-bridge = {
      url = "git+https://gitlab.com/N0m4n904/ammaster-bridge";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Deliberately not following nixpkgs: lavashell needs a newer rustc than the
    # stable channel has (1.95 cannot compile it, 1.99 can).
    nebula.url = "git+ssh://git@github.com/N0m4n904/nebula.git";
    # Upstream publishes no releases or tags, so this tracks the branch and the
    # lock file pins the revision it was last built from. Reviewed at
    # 319e84ff0baf2d0a80ffde3c2e2e7dcd0f3f94cf on 2026-11-15: every commit is by
    # the author of the foundrix input above, with no third-party contributors.
    voidport = {
      url = "github:xdevs23/voidport";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The Hyprland session's frames and shell are built on it. Only its sources and
    # build-time assets are used, so its own flake outputs are not evaluated. The
    # revision must match the one desktop/desktop-environments/hyprland/lavashell
    # pins in Cargo.toml. It is a fork of github:xdevs23/lavashell carrying fifteen
    # commits on top of upstream ff741040e2102401797e1401239d51a6905bdace: windows
    # that open and close while the app runs, whether the compositor shows a
    # window as active, window moves that start once the pointer leaves the
    # double press reach, the description of each output, other layers admitted
    # to the focus grab of a panel, icons and images drawn on whole device
    # pixels, shrunk images that average the texels under each pixel, Backspace
    # and Delete passed on when a text field has nothing to remove, ranges of a
    # text painted in their own colours, layers that keep the keyboard while they
    # are shown, the spans of a text set with a modifier, nodes shrunk by an
    # animated factor, the shrink motion tagged on the hosting wire, Caps Lock
    # changes passed through the input filter, and lock surfaces composed for the
    # monitor of their output.
    # Upstream was reviewed at that revision on 2026-12-17: every commit is by one
    # author, with no third-party contributors.
    lavashell = {
      url = "github:N0m4n904/lavashell/ee2d521d75919e03f8902ee7f069f96122590efe";
      flake = false;
    };
    # Checked on 2026-12-17: v0.24.0 is the newest release, with no known
    # security advisory.
    crane.url = "github:ipetkov/crane/v0.24.0";
  };

  outputs =
    {
      self,
      nixpkgs,
      foundrix,
      ...
    }@flakeArgs:
    let
      lib = nixpkgs.lib;
      foundrixLib = foundrix.lib;
      forAllSystems = lib.genAttrs lib.systems.flakeExposed;

      # Reconstruct foundrixPackages to match what pluggedInTo used to provide.
      foundrixPackages =
        pkgs: extraArgs:
        let
          scope = extraArgs // {
            inherit pkgs;
          };
        in
        lib.filesystem.packagesFromDirectoryRecursive {
          callPackage = pkgs.newScope scope;
          newScope = extra: pkgs.newScope (scope // extra);
          directory = foundrix + "/packages";
        };

      # Build the special args that foundrix modules expect.
      specialArgs = {
        inherit foundrix foundrixPackages;
        foundrixModules = foundrix.nixosModules;
        foundrixInputs = removeAttrs flakeArgs [ "self" ];
        foundrixIgnoreMissingInputs = false;
        inputs = removeAttrs flakeArgs [ "self" ];
        currentFlake = self;
      }
      // (import (foundrix + "/special.nix") {
        inherit lib foundrix;
        currentFlake = self;
      });

      baseModules = [
        ./configuration.nix
      ];

      # The general-purpose toolkit, composed here rather than from
      # configuration.nix so that the one configuration which does without it -
      # the console, whose store is read-only and sized in advance - says so by
      # omission, in the same place its desktop environment is chosen.
      generalHome = ./home.nix;

      # The lavashell programs of the Hyprland session need a newer rustc than the
      # stable channel has.
      pkgsUnstable = flakeArgs.nixpkgs-unstable.legacyPackages.x86_64-linux;
    in
    rec {
      nixosConfigurations = {
        nixos-desktop = lib.nixosSystem {
          inherit specialArgs;
          modules = baseModules ++ [
            generalHome
            ./desktop/desktop.nix
            ./desktop/desktop-environments/gnome/gnome.nix
            ./desktop/desktop-environments/hyprland/hyprland.nix
          ];
        };
        nixos-notebook = lib.nixosSystem {
          inherit specialArgs;
          modules = baseModules ++ [
            generalHome
            ./desktop/desktop.nix
            ./desktop/desktop-environments/cosmic/cosmic.nix
          ];
        };
        nixos-console = lib.nixosSystem {
          inherit specialArgs;
          modules = baseModules ++ [
            ./console/console.nix
            ./console/gnome.nix
          ];
        };
        nixos-server = lib.nixosSystem {
          inherit specialArgs;
          modules = baseModules ++ [
            generalHome
            ./server/server.nix
          ];
        };
      }
      // foundrixLib.deviceFramework.mkDeviceSpecificConfigurations {
        triceratops = {
          nixosConfiguration = nixosConfigurations.nixos-desktop;
          deviceConfiguration = ./desktop/devices/triceratops;
          platformModule = foundrix.nixosModules.hardware.platform.x86_64;
        };
        pteranodon = {
          nixosConfiguration = nixosConfigurations.nixos-notebook;
          deviceConfiguration = ./desktop/devices/pteranodon;
          platformModule = foundrix.nixosModules.hardware.platform.x86_64;
        };
        brachiosaurus = {
          nixosConfiguration = nixosConfigurations.nixos-server;
          deviceConfiguration = ./server/devices/brachiosaurus;
          platformModule = foundrix.nixosModules.hardware.platform.x86_64;
        };
        stegosaurus = {
          nixosConfiguration = nixosConfigurations.nixos-console;
          deviceConfiguration = ./console/devices/stegosaurus;
          platformModule = foundrix.nixosModules.hardware.platform.x86_64;
        };
      };

      # Consoles are the only image-based hosts here, and image, flasher and
      # updater artifacts are not something nixosConfigurations can express.
      # foundrix builds them from a (configuration, device) pair; pluggedInTo
      # would do this automatically but insists on pairing every configuration
      # with every device, so only the console devices are paired up, and only
      # with the console configuration.
      packages.x86_64-linux =
        let
          system = "x86_64-linux";
          pkgs = import nixpkgs { inherit system; };
          customLib = import (foundrix + "/lib") (
            specialArgs
            // {
              inherit lib;
              defaultSpecialArgs = specialArgs;
              inherit pkgs;
            }
          );
          consoleDevices = lib.attrNames (
            lib.filterAttrs (_: entryType: entryType == "directory") (builtins.readDir ./console/devices)
          );
          artifactsFor =
            device:
            (customLib.images.mkTargetOutputs {
              name = "nixos-console";
              deviceConfiguration = ./console/devices + "/${device}";
              nixosConfiguration = nixosConfigurations.nixos-console;
            }).outputs
            // {
              # foundrix builds raw disk images throughout, so the installer ISO
              # is assembled here rather than coming out of mkTargetOutputs. The
              # console it installs is the already-evaluated host of the same
              # name, which is why a device directory and its flake entry have to
              # agree.
              "nixos-console/iso:${device}:x86_64" =
                (lib.nixosSystem {
                  specialArgs = specialArgs // {
                    consoleTarget = nixosConfigurations.${device}.config;
                  };
                  modules = [
                    ./console/installer-iso.nix
                    { nixpkgs.hostPlatform = system; }
                  ];
                }).config.system.build.isoImage;
            };

          # Bound here rather than below because the umbrella update command
          # composes it, and attributes of the set being defined are not in
          # scope within it.
          update-proton-cachyos = pkgs.callPackage ./modules/gaming/update-proton-cachyos.nix { };
        in
        lib.mergeAttrsList (map artifactsFor consoleDevices)
        // {
          build-console-installer = pkgs.callPackage ./console/build-install-image.nix { };
          serve-console-update = pkgs.callPackage ./console/serve-update.nix { };

          # Not console artifacts, but this is where the flake exposes the
          # commands this configuration is maintained with.
          inherit update-proton-cachyos;
          update = pkgs.callPackage ./update.nix { inherit update-proton-cachyos; };

          hyprland-lavashell =
            pkgsUnstable.callPackage ./desktop/desktop-environments/hyprland/lavashell/package.nix
              {
                craneLib = flakeArgs.crane.mkLib pkgsUnstable;
                lavashellSource = flakeArgs.lavashell;
              };

          hyprland-frame-plugin =
            pkgsUnstable.callPackage ./desktop/desktop-environments/hyprland/frame-plugin/package.nix
              { };
        };

      devShells.x86_64-linux.hyprland-lavashell =
        let
          package = self.packages.x86_64-linux.hyprland-lavashell;
        in
        pkgsUnstable.mkShell {
          inputsFrom = [ package ];
          packages = with pkgsUnstable; [
            cargo
            rustc
            clippy
            rustfmt
            rust-analyzer
          ];
          env = package.buildEnvironment // {
            # Vulkan and Wayland are loaded at runtime, which a cargo build outside
            # Nix does not link in.
            LD_LIBRARY_PATH = lib.makeLibraryPath package.buildInputs;
          };
        };

      formatter = forAllSystems (system: nixpkgs.legacyPackages.${system}.nixfmt);
    };
}

{
  applyHomeManagerShared,
  config,
  currentFlake,
  foundrixModules,
  inputs,
  lib,
  pkgs,
  ...
}:

let
  systemctl = lib.getExe' pkgs.systemd "systemctl";
  cliphist = lib.getExe pkgs.cliphist;
  wlCopy = lib.getExe' pkgs.wl-clipboard "wl-copy";
  uwsm = lib.getExe pkgs.uwsm;
  gio = lib.getExe' pkgs.glib "gio";
  inherit (currentFlake.packages.x86_64-linux) hyprland-frame-plugin hyprland-lavashell;

  hyprlandCfg = config.foundrix.components.desktop-environments.hyprland;
  toLua = lib.generators.toLua { };

  monitors = import ./monitors.nix;
  monitorLayoutEvent = import ./monitor-layout-event.nix;
  volumeKeys = import ./volume-keys.nix;
  mainMonitor = monitors.main;

  wallpaperEnvironment = config.hyprlandWallpaper.environment;

  lockscreenPamService = "hyprland-lockscreen";
  lockscreen = pkgs.writeShellApplication {
    name = "hyprland-lockscreen";
    runtimeEnv = {
      HYPRLAND_UNLOCK_MONITOR = mainMonitor;
      HYPRLAND_LOCKSCREEN_PAM_SERVICE = lockscreenPamService;
    }
    // wallpaperEnvironment;
    text = ''exec ${lib.getExe' hyprland-lavashell "hyprland-lockscreen"} "$@"'';
  };

  # A GNOME session reaches graphical-session.target too, so anything hung off it
  # would come up during a GNOME login as well - a second polkit agent, a workspace
  # daemon polling a compositor that isn't there, a bar drawn over GNOME Shell.
  # Hyprland-side units are therefore pulled in by a target of their own, which only
  # Hyprland starts. No host runs GNOME beside Hyprland any more, so these units can
  # go back to graphical-session.target.
  sessionTarget = "hyprland-session.target";
  boundToSession.Install.WantedBy = lib.mkForce [ sessionTarget ];

  # Quoted, because systemd splits unquoted assignments at spaces.
  quotedAssignments = map (assignment: ''"${assignment}"'');
  wallpaperAssignments = lib.mapAttrsToList (name: value: "${name}=${value}") wallpaperEnvironment;

  # Handed to uwsm itself, a file name with a space shows a warning on every start.
  desktopFileLaunch = "${uwsm} app -- ${gio} launch";

  desktopStateDirectory = "hyprland-desktop";
  # %S is the state directory of the user.
  visibilityAssignment = "HYPRLAND_DESKTOP_VISIBILITY=%S/${desktopStateDirectory}/visibility.json";

in
{
  imports = [
    foundrixModules.components.desktop-environments.hyprland
    # Imported here rather than alongside the other overlays because it exists purely
    # to undo an assumption this session breaks.
    ../../../modules/overlays/signal-password-store.nix
    ./greeter.nix
    ./wallpaper.nix
    ../gnome-apps.nix
  ];

  hyprlandGreeter.enable = true;

  # NetworkState reads the network through "jc nmcli device status" and
  # "jc ip route get", so without jc on PATH the network panel and its tiles have
  # nothing to parse and come up empty. nmcli and ip are already present.
  environment.systemPackages = [ pkgs.jc ];

  # The lock screen checks the password of the locked user through this service.
  security.pam.services.${lockscreenPamService} = { };

  # Adds pam_gnome_keyring to the login stack, which greetd runs, so the login
  # password unlocks the keyring that holds Signal's database key.
  services.gnome.gnome-keyring.enable = true;

  foundrix.components = {
    desktop-environments.hyprland = {
      browser = inputs.zen-browser.packages.${pkgs.stdenv.hostPlatform.system}.beta;
      fileManager = pkgs.nautilus;
      terminal = pkgs.gnome-terminal;
      inherit lockscreen;

      monitors = monitors.rules;

      additionalBinds = [
        # Tapping the modifier on its own opens or closes the shell's overview, the
        # way tapping Super does in GNOME. A release binding fires when the key comes
        # up, so holding Super for a combination does not trigger it.
        {
          keys = "${hyprlandCfg.mainMod} + SUPER_L";
          action.lua = "hl.dsp.event(${toLua (import ./overview-event.nix)})";
          flags.release = true;
        }
      ];

      extraConfig = ''
        hl.on("hyprland.start", function()
          hl.exec_cmd(${toLua "${systemctl} --user start ${sessionTarget}"})
        end)
        ${monitorLayoutEvent.announcement}
        -- Windows are moved by dragging their title bar, so the modifier drag is
        -- redundant. Resize stays: window edges are draggable too, but the shortcut
        -- is far easier to hit on a floating layout.
        hl.unbind(${toLua "${hyprlandCfg.mainMod} + mouse:272"})
        ${volumeKeys.bindings}
      '';
    };

  };

  home-manager = applyHomeManagerShared {
    wayland.windowManager.hyprland = {
      # Plugins link against Hyprland's internals, so this one comes from the same
      # nixpkgs as the compositor foundrix runs.
      plugins = [ hyprland-frame-plugin ];

      settings = {
        config = {
          # Off globally so a VRR-capable panel only gets it by opting in through its
          # monitor rule. The reverse - on globally, off per monitor - would leave the
          # G-Sync Dell flickering if the per-monitor value lost the merge.
          misc.vrr = lib.mkForce 0;

          input.numlock_by_default = true;

          # Left on deliberately, which is also the default. Compositing the cursor
          # instead was tried to chase pointer lag on the ultrawide, and it cost a
          # permanent second cursor: with the plane unclaimed, whatever image the
          # greeter left on it stays frozen on screen for the whole session. The lag
          # turned out not to need this.
          cursor.no_hardware_cursors = false;

          # The title bar lens already shows which window is active, so foundrix's
          # gradient border would only repeat it around every window.
          general.border_size = lib.mkForce 0;

          # Hyprland starts fading the shadow at its shifted edge, so a larger offset
          # shows as a solid band below the window. The plugin takes the shadow away
          # from snapped and maximized windows.
          decoration.shadow = lib.mkForce {
            enabled = true;
            range = 40;
            render_power = 2;
            offset = [
              0
              2
            ];
            color = "rgba(00000080)";
            color_inactive = "rgba(00000050)";
          };

          # hyprland-desktop draws the wallpaper. Hyprland's own would show for a
          # moment at every login before the chosen one covers it.
          misc.disable_hyprland_logo = true;
          misc.background_color = "rgb(03060d)";
        };

        # Restated for two reasons. xray off, because with it on the blur samples only
        # the wallpaper and ignores the windows in between. And ignore_alpha above
        # zero, because these surfaces are wider than what they draw: the dock is a
        # centred pill on a full-width layer, so blurring every pixel frosts the empty
        # space beside it into a band across the screen. The threshold sits below the
        # surfaces' own alpha and above nothing at all.
        layer_rule = lib.mkForce (
          map
            (namespace: {
              match.namespace = namespace;
              ignore_alpha = 0.4;
              blur = true;
              xray = false;
            })
            [
              "hyprland-shell-bar"
              "hyprland-shell-menu"
              "hyprland-desktop-menu"
            ]
          ++ [
            # The wallpaper fades in by itself.
            {
              match.namespace = "hyprland-desktop";
              no_anim = true;
            }
            # The overview covers the whole monitor with its own blurred wallpaper, the
            # bar's strip included. Layers of a higher order sit closer to the monitor,
            # so this one stays below the bar. It fades and grows into place by itself,
            # so Hyprland's own layer fade would only drag it out.
            {
              match.namespace = "hyprland-shell-overview";
              order = 1;
              no_anim = true;
            }
          ]
        );

        # Restated rather than extended so foundrix's "suppress_event maximize" can be
        # dropped. That rule makes Hyprland ignore every client's own maximize request,
        # which is right for a tiling layout but means the maximize button a GTK app
        # draws in its own header does nothing, and double-clicking a header to
        # maximise does nothing either. The Picture-in-Picture, XWayland and wofi
        # rules are foundrix's; the Picture-in-Picture and wofi ones also take away
        # the frame, since each is just content: a video, a list to pick from.
        #
        # "frame:mode" is the key hyprland-frame-plugin registers. Without it a window
        # gets the frame its app asked for: the lens for a server-side decoration,
        # nothing for an app that draws its own.
        window_rule = lib.mkForce [
          {
            match.xwayland = true;
            no_blur = true;
          }
          {
            match.class = "^(wofi)$";
            stay_focused = true;
            "frame:mode" = "none";
          }

          # Steam draws its own title bar and window buttons without asking for
          # client-side decoration, which XWayland has no way to ask for.
          {
            match.class = "^(steam)$";
            "frame:mode" = "none";
          }

          # Zen draws its tabs where a title bar would be, so the lens keeps only its
          # grip: something to drag the window by that never opens over the tabs.
          {
            match.class = "^(zen-beta)$";
            "frame:mode" = "grip";
          }

          # Picture-in-Picture windows of Zen carry Zen's class too. A later rule
          # overrides an earlier one, so this one follows Zen's to keep videos without
          # the grip, whose bar would open over the video and catch its drags.
          # Pinned, a video stays on top of every window and follows across
          # workspaces, also over a fullscreen game or video.
          {
            match.title = "^(Picture-in-Picture)$";
            float = true;
            pin = true;
            size = [
              640
              360
            ];
            "frame:mode" = "none";
          }

          # GNOME-like windowing: nothing is tiled. Every window opens floating and is
          # positioned by dragging it, so the layout is never rearranged underneath you.
          {
            match.class = ".*";
            float = true;
          }
        ];
      };
    };

    systemd.user = {
      targets.hyprland-session.Unit = {
        Description = "Hyprland session";
        BindsTo = [ "graphical-session.target" ];
        After = [ "graphical-session.target" ];
      };

      services = {
        # hypridle binds ext-idle-notifier-v1, which GNOME does not implement, so
        # without this it crash-loops for the whole length of a GNOME session.
        hypridle = boundToSession;
        hyprpolkitagent = boundToSession;
        hypr-workspaced = boundToSession;

        hyprland-shell = boundToSession // {
          Unit = {
            Description = "Top bar and dock of the Hyprland session";
            PartOf = [ sessionTarget ];
            After = [ sessionTarget ];
          };
          Service = {
            ExecStart = lib.getExe' hyprland-lavashell "hyprland-shell";
            Environment = quotedAssignments (
              [
                "HYPRLAND_SHELL_BAR_MONITOR=${mainMonitor}"
                # The clipboard panel reads the history foundrix stores with cliphist.
                "HYPRLAND_SHELL_CLIPHIST=${cliphist}"
                "HYPRLAND_SHELL_WL_COPY=${wlCopy}"
                # The same pinned applications GNOME's dash shows, from one shared list.
                "HYPRLAND_SHELL_DOCK_APPS=${lib.concatStringsSep ":" (import ../../favourite-apps.nix)}"
                # Started as systemd units, like everything else in the session.
                "HYPRLAND_SHELL_APP_LAUNCH=${uwsm} app --"
                "HYPRLAND_SHELL_FILE_LAUNCH=${desktopFileLaunch}"
                visibilityAssignment
              ]
              ++ wallpaperAssignments
            );
            Restart = "on-failure";
          };
        };

        hyprland-desktop = boundToSession // {
          Unit = {
            Description = "Wallpaper, icons and desktop menu of the Hyprland session";
            PartOf = [ sessionTarget ];
            After = [ sessionTarget ];
          };
          Service = {
            ExecStart = lib.getExe' hyprland-lavashell "hyprland-desktop";
            StateDirectory = desktopStateDirectory;
            Environment = quotedAssignments (
              [
                "HYPRLAND_DESKTOP_ICON_MONITOR=${mainMonitor}"
                "HYPRLAND_DESKTOP_SHORTCUT_LAUNCH=${desktopFileLaunch}"
                visibilityAssignment
              ]
              ++ wallpaperAssignments
            );
            Restart = "on-failure";
          };
        };

        hyprland-frame = boundToSession // {
          Unit = {
            Description = "Title bar windows for Hyprland windows";
            PartOf = [ sessionTarget ];
            After = [ sessionTarget ];
          };
          Service = {
            ExecStart = lib.getExe' hyprland-lavashell "hyprland-frame";
            Restart = "on-failure";
          };
        };
      };
    };
  };
}

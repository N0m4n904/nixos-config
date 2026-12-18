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
  loginctl = lib.getExe' pkgs.systemd "loginctl";
  cliphist = lib.getExe pkgs.cliphist;
  wlCopy = lib.getExe' pkgs.wl-clipboard "wl-copy";
  uwsm = lib.getExe pkgs.uwsm;
  inherit (currentFlake.packages.x86_64-linux) hyprland-frame-plugin hyprland-lavashell;

  hyprlandCfg = config.foundrix.components.desktop-environments.hyprland;
  toLua = lib.generators.toLua { };

  # Mirrors the $mainMod SHIFT+V binding foundrix installs, so the bar's clipboard
  # button and the keybinding open the same picker.
  clipboardHistory = pkgs.writeShellScript "clipboard-history" (
    lib.concatStringsSep " " [
      "${cliphist} list |"
      "wofi --gtk-dark --normal-window -i --dmenu -p 'Search clipboard history…' -M multi-contains -i |"
      "${cliphist} decode |"
      wlCopy
    ]
  );

  applicationLauncher = "${hyprlandCfg.menu} --show drun -p 'Search applications…' -M multi-contains -i -O alphabetical";

  # The ultrawide, which carries the bar, the dock and the panels.
  mainMonitor = "Dell Inc. Dell AW3423DW";

  # hyprland-shell's bar asks quickshell to toggle a panel by writing the panel's
  # name to this socket in the runtime directory.
  panelSocketName = "quickshell-panels.sock";

  # GNOME also reaches graphical-session.target, so anything hung off it would come
  # up during a GNOME login too - a second polkit agent, a workspace daemon polling a
  # compositor that isn't there, a bar drawn over GNOME Shell. Hyprland-side units are
  # therefore pulled in by a target of their own, which only Hyprland starts.
  sessionTarget = "hyprland-session.target";
  boundToSession.Install.WantedBy = lib.mkForce [ sessionTarget ];

  # Hyprland has no minimise - a window is on a workspace or it is nowhere - so the
  # closest equivalent is parking it on a special workspace. The dock and the
  # $mainMod+N binding below bring windows back from it.
  minimizedWorkspace = "minimized";

in
{
  imports = [
    foundrixModules.components.desktop-environments.hyprland
    foundrixModules.components.gui.quickshell
    # Imported here rather than alongside the other overlays because it exists purely
    # to undo an assumption this session breaks.
    ../../../modules/overlays/signal-password-store.nix
  ];

  # foundrix's hyprland component brings up greetd, whose unit is aliased to
  # display-manager.service - the unit GDM already owns, so enabling both breaks
  # activation. Hyprland is an additional session on this host rather than a
  # replacement, so GDM stays the display manager and offers "Hyprland (UWSM)"
  # in its session picker.
  services.greetd.enable = lib.mkForce false;

  # NetworkState reads the network through "jc nmcli device status" and
  # "jc ip route get", so without jc on PATH the network panel and its tiles have
  # nothing to parse and come up empty. nmcli and ip are already present.
  environment.systemPackages = [ pkgs.jc ];

  foundrix.components = {
    desktop-environments.hyprland = {
      browser = inputs.zen-browser.packages.${pkgs.stdenv.hostPlatform.system}.beta;
      fileManager = pkgs.nautilus;
      terminal = pkgs.gnome-terminal;

      # Matched by description, not connector: the ultrawide and the ViewSonic come up
      # as DP-2/DP-3 depending on which port each cable lands in, and there is no DP-1
      # on this machine at all. Descriptions are matched as prefixes, so the serial is
      # left out.
      #
      # Positions are explicit rather than "auto", which merely lays panels out in the
      # order Hyprland happens to process them. Left to right, vertically centred on
      # the taller middle panel:
      #
      #   0,180        1920,0                     5360,180
      #   ViewSonic    Dell AW3423DW (ultrawide)  BenQ
      #   1920x1080    3440x1440                  1920x1080
      #
      # Only the ViewSonic opts into VRR. The Dell is the AW3423DW, the variant with a
      # hardware G-Sync module, which an AMD GPU cannot drive properly - leaving VRR on
      # makes it flicker. The BenQ reports no VRR capability at all.
      monitors = [
        {
          output = "desc:ViewSonic Corporation XG2401 SERIES";
          mode = "1920x1080@144";
          position = "0x180";
          scale = 1;
          vrr = 1;
        }
        {
          output = "desc:${mainMonitor}";
          mode = "3440x1440@175";
          position = "1920x0";
          scale = 1;
        }
        {
          output = "desc:BNQ BenQ EW2440L";
          mode = "1920x1080@60";
          position = "5360x180";
          scale = 1;
        }
      ];

      # Window placement reads its state over Hyprland's IPC socket, which changes
      # identity when the compositor's socket is re-created.
      hyprWorkspacedOnReconnectRestart = "quickshell-topbar.service";

      additionalBinds = [
        # Tapping the modifier on its own opens the launcher, the way tapping Super
        # opens the overview in GNOME. A release binding fires when the key comes up,
        # so holding Super for a combination does not trigger it.
        {
          keys = "${hyprlandCfg.mainMod} + SUPER_L";
          action.exec = applicationLauncher;
          flags.release = true;
        }
        # Retrieve anything sent away by the minimise button.
        {
          keys = "${hyprlandCfg.mainMod} + N";
          action.lua = "hl.dsp.workspace.toggle_special(${toLua minimizedWorkspace})";
        }
      ];

      extraConfig = ''
        hl.on("hyprland.start", function()
          hl.exec_cmd(${toLua "${systemctl} --user start ${sessionTarget}"})
        end)

        -- Windows are moved by dragging their title bar, so the modifier drag is
        -- redundant. Resize stays: window edges are draggable too, but the shortcut
        -- is far easier to hit on a floating layout.
        hl.unbind(${toLua "${hyprlandCfg.mainMod} + mouse:272"})
      '';
    };

    gui.quickshell.instances.topbar = {
      configPath = ./quickshell/topbar;
      modules.common = ./quickshell/common;

      # The shell resolves no binaries itself: every action it can trigger arrives as
      # a store path, so a missing tool fails the build instead of a button.
      environment = {
        # The panels belong on the main screen only. Matched on part of the model
        # rather than the connector, which is not stable across cable moves.
        QS_BAR_SCREEN = "AW3423DW";

        QS_PANEL_SOCKET_NAME = panelSocketName;
        QS_LOCK_COMMAND = "${loginctl} lock-session";
        QS_LOGOUT_COMMAND = "${uwsm} stop";
        QS_REBOOT_COMMAND = "${systemctl} reboot";
        QS_POWEROFF_COMMAND = "${systemctl} poweroff";
      };
    };
  };

  home-manager = applyHomeManagerShared {
    wayland.windowManager.hyprland = {
      # Plugins link against Hyprland's internals, so this one comes from the same
      # nixpkgs as the compositor foundrix runs.
      plugins = [ hyprland-frame-plugin ];

      settings = {
        config = {
          # GNOME focuses on click; foundrix defaults to focus-follows-mouse, which
          # makes keystrokes land in whatever the pointer happens to be resting over.
          input.follow_mouse = lib.mkForce 0;

          # Off globally so a VRR-capable panel only gets it by opting in through its
          # monitor rule. The reverse - on globally, off per monitor - would leave the
          # G-Sync Dell flickering if the per-monitor value lost the merge.
          misc.vrr = lib.mkForce 0;

          # Left on deliberately, which is also the default. Compositing the cursor
          # instead was tried to chase pointer lag on the ultrawide, and it cost a
          # permanent second cursor: with the plane unclaimed, whatever image the
          # greeter left on it stays frozen on screen for the whole session. The lag
          # turned out not to need this.
          cursor.no_hardware_cursors = false;

          # The title bar lens already shows which window is active, so foundrix's
          # gradient border would only repeat it around every window.
          general.border_size = lib.mkForce 0;
        };

        # Restated for two reasons. xray off, because with it on the blur samples only
        # the wallpaper and ignores windows - and with no wallpaper engine running the
        # surfaces would frost over plain black, so their transparency would buy
        # nothing. And ignore_alpha above zero, because these surfaces are wider than
        # what they draw: the dock is a centred pill on a full-width layer, so blurring
        # every pixel frosts the empty space beside it into a band across the screen.
        # The threshold sits below the surfaces' own alpha and above nothing at all.
        layer_rule = lib.mkForce (
          map
            (namespace: {
              match.namespace = namespace;
              ignore_alpha = 0.4;
              blur = true;
              xray = false;
            })
            [
              "topbar"
              "quickshell"
              "hyprland-shell-bar"
              "hyprland-shell-menu"
            ]
        );

        # Restated rather than extended so foundrix's "suppress_event maximize" can be
        # dropped. That rule makes Hyprland ignore every client's own maximize request,
        # which is right for a tiling layout but means the maximize button a GTK app
        # draws in its own header does nothing, and double-clicking a header to
        # maximise does nothing either. The first three are foundrix's; the
        # Picture-in-Picture and wofi ones also take away the frame, since each is
        # just content: a video, a list to pick from.
        #
        # "frame:mode" is the key hyprland-frame-plugin registers. Without it a window
        # gets the frame its app asked for: the lens for a server-side decoration,
        # nothing for an app that draws its own.
        window_rule = lib.mkForce [
          {
            match.title = "^(Picture-in-Picture)$";
            float = true;
            size = [
              640
              360
            ];
            "frame:mode" = "none";
          }
          {
            match.xwayland = true;
            no_blur = true;
          }
          {
            match.class = "^(wofi)$";
            stay_focused = true;
            "frame:mode" = "none";
          }

          # Zen draws its tabs where a title bar would be, so the lens keeps only its
          # grip: something to drag the window by that never opens over the tabs.
          {
            match.class = "^(zen-beta)$";
            "frame:mode" = "grip";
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

    # xdg-desktop-portal stops at the first directory holding a matching file and
    # reads ~/.config before /etc, so the portals.conf GNOME puts there shadows the
    # system-wide hyprland-portals.conf. It prefers GNOME's backend, which under
    # Hyprland serves settings only, so file choosers and print dialogs never open.
    xdg.portal.config.hyprland.default = [
      "hyprland"
      "gtk"
    ];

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
        quickshell-topbar = boundToSession;

        hyprland-shell = boundToSession // {
          Unit = {
            Description = "Top bar and dock of the Hyprland session";
            PartOf = [ sessionTarget ];
            After = [ sessionTarget ];
          };
          Service = {
            ExecStart = lib.getExe' hyprland-lavashell "hyprland-shell";
            # Quoted, because systemd splits unquoted assignments at spaces.
            Environment = map (assignment: ''"${assignment}"'') [
              "HYPRLAND_SHELL_BAR_MONITOR=${mainMonitor}"
              "HYPRLAND_SHELL_CLIPBOARD_HISTORY=${clipboardHistory}"
              "HYPRLAND_SHELL_PANEL_SOCKET=%t/${panelSocketName}"
              # The same pinned applications GNOME's dash shows, from one shared list.
              "HYPRLAND_SHELL_DOCK_APPS=${lib.concatStringsSep ":" (import ../../favourite-apps.nix)}"
              # Started as systemd units, like everything else in the session.
              "HYPRLAND_SHELL_APP_LAUNCH=${uwsm} app --"
              "HYPRLAND_SHELL_LAUNCHER=${applicationLauncher}"
              "HYPRLAND_SHELL_MINIMIZED_WORKSPACE=${minimizedWorkspace}"
            ];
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
            Environment = [ "HYPRLAND_FRAME_MINIMIZED_WORKSPACE=${minimizedWorkspace}" ];
            Restart = "on-failure";
          };
        };
      };
    };
  };
}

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
  inherit (currentFlake.packages.x86_64-linux) hyprland-frame-plugin hyprland-lavashell;

  hyprlandCfg = config.foundrix.components.desktop-environments.hyprland;
  toLua = lib.generators.toLua { };

  # The ultrawide, which carries the bar, the dock and the panels.
  mainMonitor = "Dell Inc. Dell AW3423DW";

  # Which of the wallpapers Hyprland ships it draws behind the windows. The shell
  # draws the same picture, blurred, behind its overview, and the lock screen
  # behind its password field.
  defaultWallpaper = 0;
  wallpaper = "${config.programs.hyprland.package}/share/hypr/wall${toString defaultWallpaper}.png";

  lockscreenPamService = "hyprland-lockscreen";
  lockscreen = pkgs.writeShellApplication {
    name = "hyprland-lockscreen";
    runtimeEnv = {
      HYPRLAND_LOCKSCREEN_MONITOR = mainMonitor;
      HYPRLAND_LOCKSCREEN_WALLPAPER = wallpaper;
      HYPRLAND_LOCKSCREEN_PAM_SERVICE = lockscreenPamService;
    };
    text = ''exec ${lib.getExe' hyprland-lavashell "hyprland-lockscreen"} "$@"'';
  };

  # GNOME also reaches graphical-session.target, so anything hung off it would come
  # up during a GNOME login too - a second polkit agent, a workspace daemon polling a
  # compositor that isn't there, a bar drawn over GNOME Shell. Hyprland-side units are
  # therefore pulled in by a target of their own, which only Hyprland starts.
  sessionTarget = "hyprland-session.target";
  boundToSession.Install.WantedBy = lib.mkForce [ sessionTarget ];

in
{
  imports = [
    foundrixModules.components.desktop-environments.hyprland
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

  # The lock screen checks the password of the locked user through this service.
  security.pam.services.${lockscreenPamService} = { };

  foundrix.components = {
    desktop-environments.hyprland = {
      browser = inputs.zen-browser.packages.${pkgs.stdenv.hostPlatform.system}.beta;
      fileManager = pkgs.nautilus;
      terminal = pkgs.gnome-terminal;
      inherit lockscreen;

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
      #
      # Only the Dell's panel shows 10 bits per colour and HDR, so only it asks for
      # them; HDR output needs the 10 bits.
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
          bitdepth = 10;
          cm = "hdr";
          # SDR windows keep the look they have on an SDR output: gamma 2.2 rather
          # than the piecewise sRGB curve, which lifts the shadows, and a white
          # about as bright as the panel's SDR mode instead of Hyprland's 80 nits.
          sdr_eotf = "gamma22";
          sdr_max_luminance = 250;
          sdrsaturation = 1.1;
        }
        {
          output = "desc:BNQ BenQ EW2440L";
          mode = "1920x1080@60";
          position = "5360x180";
          scale = 1;
        }
      ];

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

        -- Windows are moved by dragging their title bar, so the modifier drag is
        -- redundant. Resize stays: window edges are draggable too, but the shortcut
        -- is far easier to hit on a floating layout.
        hl.unbind(${toLua "${hyprlandCfg.mainMod} + mouse:272"})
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

          # Left on deliberately, which is also the default. Compositing the cursor
          # instead was tried to chase pointer lag on the ultrawide, and it cost a
          # permanent second cursor: with the plane unclaimed, whatever image the
          # greeter left on it stays frozen on screen for the whole session. The lag
          # turned out not to need this.
          cursor.no_hardware_cursors = false;

          # The title bar lens already shows which window is active, so foundrix's
          # gradient border would only repeat it around every window.
          general.border_size = lib.mkForce 0;

          misc.force_default_wallpaper = lib.mkForce defaultWallpaper;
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
              "hyprland-shell-bar"
              "hyprland-shell-menu"
            ]
          ++ [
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
          # Pinned, a video stays on top and follows across workspaces. Hyprland
          # blocks input to every unpinned window sharing a workspace with a
          # maximized one, which would leave the video unreachable.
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
              # The clipboard panel reads the history foundrix stores with cliphist.
              "HYPRLAND_SHELL_CLIPHIST=${cliphist}"
              "HYPRLAND_SHELL_WL_COPY=${wlCopy}"
              # The same pinned applications GNOME's dash shows, from one shared list.
              "HYPRLAND_SHELL_DOCK_APPS=${lib.concatStringsSep ":" (import ../../favourite-apps.nix)}"
              # Started as systemd units, like everything else in the session.
              "HYPRLAND_SHELL_APP_LAUNCH=${uwsm} app --"
              "HYPRLAND_SHELL_WALLPAPER=${wallpaper}"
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
            Restart = "on-failure";
          };
        };
      };
    };
  };
}

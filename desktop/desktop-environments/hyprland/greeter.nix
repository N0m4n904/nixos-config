# SPDX-License-Identifier: GPL-3.0-only
# The login screen of the Hyprland session: greetd starts a Hyprland that runs
# nothing but hyprland-greeter, the glass column of the lock screen with the
# user's name above the password field. When the greeter cannot come up or
# ends without a session to start, tuigreet asks for the login on the console
# instead, so a broken greeter never locks anyone out.
{
  config,
  currentFlake,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.hyprlandGreeter;
  inherit (currentFlake.packages.x86_64-linux) hyprland-lavashell;
  hyprland = config.programs.hyprland.package;
  monitors = import ./monitors.nix;
  toLua = lib.generators.toLua { };
  account = config.users.users.${cfg.user};
  normalUsers = lib.attrNames (lib.filterAttrs (_: user: user.isNormalUser) config.users.users);

  # greetd hands the greeter and the session tty1 as their output, so whatever
  # they print stays on the console between the greeter and the desktop. The
  # journal takes it instead.
  toJournal = identifier: "${lib.getExe' pkgs.systemd "systemd-cat"} --identifier=${identifier}";
  setterm = lib.getExe' pkgs.util-linux "setterm";

  # The command line greetd runs as the user once the login is accepted. greetd
  # hands it to the shell, so it is one line, the way tuigreet's --cmd takes it.
  sessionCommand = "${toJournal "uwsm"} ${lib.getExe pkgs.uwsm} start hyprland-uwsm.desktop";

  greeter = pkgs.writeShellApplication {
    name = "hyprland-greeter";
    runtimeEnv = {
      HYPRLAND_GREETER_USER = cfg.user;
      HYPRLAND_GREETER_DISPLAY_NAME = if account.description != "" then account.description else cfg.user;
      HYPRLAND_GREETER_SESSION = sessionCommand;
      HYPRLAND_UNLOCK_MONITOR = monitors.main;
      HYPRLAND_UNLOCK_WALLPAPER = cfg.wallpaper;
    };
    text = ''exec ${lib.getExe' hyprland-lavashell "hyprland-greeter"} "$@"'';
  };

  # Runs inside the greeter's Hyprland. The greeter ends with success only once
  # greetd has a session to start, which the marker file hands to the script
  # outside Hyprland; Hyprland itself is ended either way.
  greeterInHyprland = pkgs.writeShellApplication {
    name = "hyprland-greeter-in-hyprland";
    text = ''
      if ${lib.getExe greeter}; then
        touch "$HYPRLAND_GREETER_SESSION_STARTED"
      fi
      exec ${lib.getExe' hyprland "hyprctl"} dispatch 'hl.dsp.exit()'
    '';
  };

  hyprlandConfig = pkgs.writeText "hyprland-greeter.lua" (
    lib.concatMapStrings (rule: "hl.monitor(${toLua rule})\n") monitors.rules
    + ''
      hl.config(${
        toLua {
          # The session's keyboard layout, so the password is typed as in the session.
          inherit (config.home-manager.users.${cfg.user}.wayland.windowManager.hyprland.settings.config)
            input
            ;
          misc = {
            disable_hyprland_logo = true;
            disable_splash_rendering = true;
            # Started without start-hyprland on purpose: its watchdog brings a
            # crashed Hyprland back in safe mode, without the greeter and without
            # falling back to tuigreet.
            disable_watchdog_warning = true;
          };
          ecosystem = {
            no_update_news = true;
            no_donation_nag = true;
          };
        }
      })
      hl.on("hyprland.start", function()
        hl.exec_cmd(${toLua (lib.getExe greeterInHyprland)})
      end)
    ''
  );

  tuigreet = "${lib.getExe pkgs.tuigreet} --time --remember --cmd ${lib.escapeShellArg sessionCommand}";

  greeterSession = pkgs.writeShellApplication {
    name = "hyprland-greeter-session";
    text = ''
      outcome=$(mktemp --directory)
      trap 'rm -r "$outcome"' EXIT
      ${setterm} --term linux --cursor off
      HYPRLAND_GREETER_SESSION_STARTED="$outcome/session-started" \
        ${toJournal "hyprland-greeter"} ${lib.getExe' hyprland "Hyprland"} --config ${hyprlandConfig} ||
        echo "the greeter's Hyprland ended with a failure" >&2
      if [ -e "$outcome/session-started" ]; then
        exit 0
      fi
      echo "the greeter ended without a session to start, so tuigreet asks instead" >&2
      ${setterm} --term linux --cursor on
      ${tuigreet}
    '';
  };
in
{
  options.hyprlandGreeter = {
    enable = lib.mkEnableOption "logging in to the Hyprland session through its glass greeter under greetd";

    user = lib.mkOption {
      type = lib.types.str;
      default =
        if lib.length normalUsers == 1 then
          lib.head normalUsers
        else
          throw "hyprlandGreeter.user has to name the account to log in, as there is not exactly one normal user";
      defaultText = lib.literalMD "the only normal user";
      description = ''
        Account the greeter logs in. Its description, or else its name, is
        shown above the password field.
      '';
    };

    wallpaper = lib.mkOption {
      type = lib.types.path;
      description = "Picture the greeter shows, blurred, behind its column.";
    };
  };

  config = lib.mkIf cfg.enable {
    # Kernel warnings would land on the black console between the greeter and
    # the desktop; errors and worse still reach it.
    boot.consoleLogLevel = 3;

    services.greetd = {
      enable = true;
      # Clears tty1 of the boot text before the greeter starts, and gives
      # tuigreet, the fallback, the console it needs.
      useTextGreeter = true;
      settings.default_session = {
        # Replaces the tuigreet foundrix starts, which stays as the fallback.
        command = lib.mkForce (lib.getExe greeterSession);
        user = "greeter";
      };
    };
  };
}

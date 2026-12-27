# Keeps the desktop from locking while Game Mode is used.
#
# The desktop stays open behind Game Mode but sees none of its input, so its idle
# timers would run out and leave a lock screen to return to.
{
  config,
  lib,
  pkgs,
  ...
}:

{
  systemd.services.game-mode-idle-inhibit = {
    description = "Report the computer as in use during Game Mode";
    wantedBy = [ "gamescope-session.service" ];
    bindsTo = [ "gamescope-session.service" ];
    after = [ "gamescope-session.service" ];
    serviceConfig.ExecStart = lib.escapeShellArgs [
      (lib.getExe' config.systemd.package "systemd-inhibit")
      "--what=idle"
      "--mode=block"
      "--who=Game Mode"
      "--why=Input goes to Game Mode instead of the desktop"
      (lib.getExe' pkgs.coreutils "sleep")
      "infinity"
    ];
  };
}

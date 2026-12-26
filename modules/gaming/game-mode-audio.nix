# Gives Game Mode its own default sound output and microphone.
#
# gamescope has no say in sound: Steam and the games play to the default devices
# of PipeWire, which Game Mode shares with the desktop it leaves running. They
# are therefore changed for as long as the session lasts, and put back however
# it ends.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.gameModeAudio;

  # The settings WirePlumber keeps the user's choice of default devices in.
  devices = {
    "default.configured.audio.sink" = cfg.output;
    "default.configured.audio.source" = cfg.microphone;
  };

  chosenDevices = (pkgs.formats.json { }).generate "game-mode-audio.json" (
    lib.mapAttrs (_: name: { inherit name; }) devices
  );

  setDefaults = pkgs.writeShellApplication {
    name = "set-default-audio-devices";
    runtimeInputs = [
      config.services.pipewire.package
      pkgs.jq
    ];
    text = ''
      jq --raw-output 'to_entries[] | .key, (.value | tojson)' "$1" |
        while read -r setting && read -r device; do
          if [ "$device" = null ]; then
            pw-metadata --delete 0 "$setting"
          else
            pw-metadata 0 "$setting" "$device" Spa:String:JSON
          fi
        done
    '';
  };

  enter = pkgs.writeShellApplication {
    name = "enter-game-mode-audio";
    runtimeInputs = [
      config.services.pipewire.package
      pkgs.jq
      setDefaults
    ];
    text = ''
      XDG_RUNTIME_DIR=/run/user/$(id --user)
      export XDG_RUNTIME_DIR
      pw-dump | jq --slurpfile chosen ${chosenDevices} '
        [ .[] | select(.props."metadata.name" == "default") | .metadata[] | { key, value } ]
        | from_entries as $current
        | $chosen[0] | with_entries(.value = $current[.key])
      ' > "$RUNTIME_DIRECTORY/desktop.json.part"
      mv "$RUNTIME_DIRECTORY/desktop.json.part" "$RUNTIME_DIRECTORY/desktop.json"
      set-default-audio-devices ${chosenDevices}
    '';
  };

  leave = pkgs.writeShellApplication {
    name = "leave-game-mode-audio";
    runtimeInputs = [ setDefaults ];
    text = ''
      # Without the file, Game Mode ended before any device was changed.
      [ -e "$RUNTIME_DIRECTORY/desktop.json" ] || exit 0
      XDG_RUNTIME_DIR=/run/user/$(id --user)
      export XDG_RUNTIME_DIR
      set-default-audio-devices "$RUNTIME_DIRECTORY/desktop.json"
    '';
  };
in
{
  options.gameModeAudio = {
    user = lib.mkOption {
      type = lib.types.str;
      description = "Account whose Game Mode gets the devices.";
    };
    output = lib.mkOption {
      type = lib.types.str;
      description = "PipeWire node games play to, as `wpctl status --name` lists it.";
    };
    microphone = lib.mkOption {
      type = lib.types.str;
      description = "PipeWire node games record from, as `wpctl status --name` lists it.";
    };
  };

  config.systemd.services.game-mode-audio = {
    description = "Default sound devices of Game Mode";
    wantedBy = [ "gamescope-session.service" ];
    bindsTo = [ "gamescope-session.service" ];
    after = [ "gamescope-session.service" ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      User = cfg.user;
      RuntimeDirectory = "game-mode-audio";
      ExecStart = lib.getExe enter;
      # Unlike ExecStop, this also runs when Game Mode ends during ExecStart.
      ExecStopPost = lib.getExe leave;
      TimeoutStartSec = "10s";
    };
  };
}

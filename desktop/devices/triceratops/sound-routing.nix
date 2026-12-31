# Which channel of the GoXLR each program plays to, and the default devices of
# everything else.
{ lib, ... }:
let
  goxlr = import ./goxlr-nodes.nix;

  # Above the priority WirePlumber gives any other sound device by itself.
  defaultDevicePriority = 3000;

  programsByOutput = {
    ${goxlr.outputs.music} = [
      { "application.name" = "Zen"; }
      { "application.name" = "spotify"; }
      { "application.id" = "io.github.celluloid_player.Celluloid"; }
    ];
    ${goxlr.outputs.chat} = [
      { "application.process.binary" = "~^\\.?DiscordPTB(-wrapped)?$"; }
      { "application.name" = "vesktop"; }
      { "application.name" = "Signal"; }
      # The calls of Signal.
      { "application.name" = "ringrtc"; }
    ];
  };

  streamRules."stream.rules" = lib.mapAttrsToList (output: programs: {
    matches = map (program: program // { "media.class" = "Stream/Output/Audio"; }) programs;
    actions.update-props."target.object" = output;
  }) programsByOutput;
in
{
  services.pipewire = {
    # Programs reach PipeWire directly or through its PulseAudio server, and each
    # way reads its own configuration.
    extraConfig = {
      client."50-goxlr-channels" = streamRules;
      pipewire-pulse."50-goxlr-channels" = streamRules;
    };

    wireplumber.extraConfig."50-default-devices" = {
      # WirePlumber otherwise prefers the devices chosen last over the priority.
      "wireplumber.settings"."node.restore-default-targets" = false;
      "monitor.alsa.rules" = [
        {
          matches = [
            { "node.name" = goxlr.outputs.system; }
            { "node.name" = goxlr.chatMicrophone; }
          ];
          actions.update-props."priority.session" = defaultDevicePriority;
        }
      ];
    };
  };
}

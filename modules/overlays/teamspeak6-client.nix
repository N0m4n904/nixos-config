{
  # TeamSpeak deletes superseded pre-releases from its download server, so the
  # beta5.2 tarball nixos-unstable pins is gone. Fetch beta5.3 from the Internet
  # Archive instead, as nixpkgs#601375 does. Drop this module once that lands.
  nixpkgs-unstable.overlays = [
    (final: prev: {
      teamspeak6-client = prev.teamspeak6-client.overrideAttrs (_: {
        version = "6.0.0-beta5.3";
        src = final.fetchurl {
          url = "https://web.archive.org/web/20261212135413/https://files.teamspeak-services.com/pre_releases/client/6.0.0-beta5.3/teamspeak-client.tar.xz";
          hash = "sha256-huSjPe8suSKbhvvaNLsRKYVfu76YcM6oIUGZFL83jTU=";
        };
      });
    })
  ];
}

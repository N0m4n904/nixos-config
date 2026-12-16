{
  # pip-on-top v13 from extensions.gnome.org declares shell versions up to 50,
  # so GNOME 51 refuses to load it. Upstream only added "51" to metadata.json
  # (Rafostar/gnome-shell-extension-pip-on-top@84c5876) without publishing a
  # new release. Drop this module once a release with GNOME 51 lands in nixpkgs.
  nixpkgs.overlays = [
    (final: prev: {
      gnomeExtensions = prev.gnomeExtensions // {
        pip-on-top = prev.gnomeExtensions.pip-on-top.overrideAttrs (old: {
          nativeBuildInputs = old.nativeBuildInputs ++ [ final.buildPackages.jq ];
          postPatch = ''
            jq '."shell-version" += ["51"]' metadata.json > metadata.json.new
            mv metadata.json.new metadata.json
          '';
        });
      };
    })
  ];
}

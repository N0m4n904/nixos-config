# SPDX-License-Identifier: GPL-3.0-only
# The monitors of triceratops, read by the Hyprland session and by the Hyprland
# the greeter runs in, so the login screen comes up in the layout the session
# keeps.
rec {
  # The ultrawide, which carries the bar, the dock and the panels, and the
  # password field of the lock screen and the greeter.
  main = "Dell Inc. Dell AW3423DW";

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
  # them; HDR output needs the 10 bits. Over DisplayPort the panel receives 10
  # bits only up to 144 Hz. At its 175 Hz mode amdgpu sends 8, which bands dark
  # gradients under HDR.
  rules = [
    {
      output = "desc:ViewSonic Corporation XG2401 SERIES";
      mode = "1920x1080@144";
      position = "0x180";
      scale = 1;
      vrr = 1;
    }
    {
      output = "desc:${main}";
      mode = "3440x1440@144";
      position = "1920x0";
      scale = 1;
      bitdepth = 10;
      cm = "hdr";
      # SDR windows keep the look they have on an SDR output: gamma 2.2 rather
      # than the piecewise sRGB curve, which lifts the shadows, and a white
      # about as bright as the panel's SDR mode instead of Hyprland's 80 nits.
      sdr_eotf = "gamma22";
      sdr_max_luminance = 250;
      sdrsaturation = 1.3;
    }
    {
      output = "desc:BNQ BenQ EW2440L";
      mode = "1920x1080@60";
      position = "5360x180";
      scale = 1;
    }
  ];
}

# The PipeWire nodes of the GoXLR, as `wpctl status --name` lists them.
{
  outputs = {
    system = "alsa_output.usb-TC-Helicon_GoXLR-00.HiFi__Speaker__sink";
    music = "alsa_output.usb-TC-Helicon_GoXLR-00.HiFi__Line2__sink";
    chat = "alsa_output.usb-TC-Helicon_GoXLR-00.HiFi__Headphones__sink";
  };
  chatMicrophone = "alsa_input.usb-TC-Helicon_GoXLR-00.HiFi__Headset__source";
}

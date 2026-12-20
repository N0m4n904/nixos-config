// SPDX-License-Identifier: GPL-3.0-only
use hyprland_shell_data::media::Playback;
use lavashell::prelude::Icon;
use lavashell_lucide as lucide;

pub fn arrow() -> &'static Icon {
    loaded(&lucide::ARROW_RIGHT)
}

pub fn checking() -> &'static Icon {
    loaded(&lucide::LOADER_CIRCLE)
}

pub fn caps_lock() -> &'static Icon {
    loaded(&lucide::ARROW_BIG_UP)
}

pub fn bell() -> &'static Icon {
    loaded(&lucide::BELL)
}

pub fn restart() -> &'static Icon {
    loaded(&lucide::ROTATE_CW)
}

pub fn shut_down() -> &'static Icon {
    loaded(&lucide::POWER)
}

pub fn previous() -> &'static Icon {
    loaded(&lucide::SKIP_BACK)
}

pub fn next() -> &'static Icon {
    loaded(&lucide::SKIP_FORWARD)
}

pub fn playback(playback: Playback) -> &'static Icon {
    match playback {
        Playback::Playing => loaded(&lucide::PAUSE),
        Playback::Paused | Playback::Stopped => loaded(&lucide::PLAY),
    }
}

fn loaded(icon: &'static lucide::EncodedIcon) -> &'static Icon {
    let Ok(icon) = icon.icon();
    icon
}

// SPDX-License-Identifier: GPL-3.0-only
use crate::event::{DESKTOP_VISIBILITY_CHANGED, WALLPAPER_CHANGED};
use crate::integer_option::IntegerOption;
use crate::lua_string;
use crate::{
    Client, EventRefusal, InstanceError, Monitor, RequestError, WindowAddress, WindowEvent,
    WindowFrameMode, WindowPlacement,
};
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

const REFUSAL_PREFIX: &str = "error:";

#[derive(Clone, Debug)]
pub struct Instance {
    directory: PathBuf,
}

impl Instance {
    pub fn from_environment() -> Result<Self, InstanceError> {
        let runtime =
            env::var_os("XDG_RUNTIME_DIR").ok_or(InstanceError::Unset("XDG_RUNTIME_DIR"))?;
        let signature = env::var_os("HYPRLAND_INSTANCE_SIGNATURE")
            .ok_or(InstanceError::Unset("HYPRLAND_INSTANCE_SIGNATURE"))?;
        Ok(Self::in_directory(
            Path::new(&runtime).join("hypr").join(signature),
        ))
    }

    #[must_use]
    pub fn in_directory(directory: PathBuf) -> Self {
        Self { directory }
    }

    pub fn events(&self) -> Result<Events, RequestError> {
        let stream = self.connect(".socket2.sock")?;
        Ok(Events {
            reader: BufReader::new(stream),
        })
    }

    pub fn clients(&self) -> Result<Vec<Client>, RequestError> {
        Client::list_from_json(&self.request("j/clients")?)
    }

    pub fn monitors(&self) -> Result<Vec<Monitor>, RequestError> {
        Monitor::list_from_json(&self.request("j/monitors")?)
    }

    pub fn frame_modes(&self) -> Result<Vec<WindowFrameMode>, RequestError> {
        WindowFrameMode::list_from_json(&self.request("j/framemodes")?)
    }

    pub fn placements(&self) -> Result<Vec<WindowPlacement>, RequestError> {
        WindowPlacement::list_from_json(&self.request("j/frameplacements")?)
    }

    pub fn window_rounding(&self) -> Result<u32, RequestError> {
        let rounding = self.integer_option(IntegerOption::WindowRounding)?;
        u32::try_from(rounding).map_err(|source| RequestError::WindowRounding { rounding, source })
    }

    pub fn close_window(&self, address: WindowAddress) -> Result<(), RequestError> {
        self.dispatch(&format!(
            "hl.dsp.window.close({{ window = \"{}\" }})",
            address.selector()
        ))
    }

    // Hyprland leaves a window where it is in the stack when it focuses it.
    pub fn bring_window_to_front(&self, address: WindowAddress) -> Result<(), RequestError> {
        let window = address.selector();
        self.dispatch(&format!("hl.dsp.focus({{ window = \"{window}\" }})"))?;
        self.dispatch(&format!(
            "hl.dsp.window.alter_zorder({{ mode = \"top\", window = \"{window}\" }})"
        ))
    }

    pub fn run_command(&self, command: &str) -> Result<(), RequestError> {
        self.dispatch(&format!("hl.dsp.exec_cmd({})", lua_string::quoted(command)))
    }

    /// Runs `command` with the path of `file` as its last argument.
    pub fn run_command_on_file(&self, command: &str, file: &Path) -> Result<(), RequestError> {
        let path = (file.to_str()).ok_or_else(|| RequestError::PathNotText(file.to_owned()))?;
        let quoted = shlex::try_quote(path).map_err(|source| RequestError::PathUnquotable {
            path: file.to_owned(),
            source,
        })?;
        self.run_command(&format!("{command} {quoted}"))
    }

    pub fn announce_wallpaper_change(&self) -> Result<(), RequestError> {
        self.announce(WALLPAPER_CHANGED)
    }

    pub fn announce_desktop_visibility_change(&self) -> Result<(), RequestError> {
        self.announce(DESKTOP_VISIBILITY_CHANGED)
    }

    pub fn exit(&self) -> Result<(), RequestError> {
        self.dispatch("hl.dsp.exit()")
    }

    fn integer_option(&self, option: IntegerOption) -> Result<i64, RequestError> {
        option.value_from_json(&self.request(&format!("j/getoption {}", option.name()))?)
    }

    fn announce(&self, event: &str) -> Result<(), RequestError> {
        self.dispatch(&format!("hl.dsp.event({})", lua_string::quoted(event)))
    }

    fn dispatch(&self, expression: &str) -> Result<(), RequestError> {
        let answer = self.request(&format!("/dispatch {expression}"))?;
        if answer.starts_with(REFUSAL_PREFIX) {
            return Err(RequestError::Refused(answer));
        }
        Ok(())
    }

    fn request(&self, command: &str) -> Result<String, RequestError> {
        let mut stream = self.connect(".socket.sock")?;
        stream
            .write_all(command.as_bytes())
            .map_err(RequestError::Send)?;
        io::read_to_string(stream).map_err(RequestError::Receive)
    }

    fn connect(&self, socket: &str) -> Result<UnixStream, RequestError> {
        let path = self.directory.join(socket);
        UnixStream::connect(&path).map_err(|source| RequestError::Connect { path, source })
    }
}

pub struct Events {
    reader: BufReader<UnixStream>,
}

impl Events {
    pub fn stopper(&self) -> Result<EventsStopper, RequestError> {
        (self.reader.get_ref().try_clone())
            .map(EventsStopper)
            .map_err(RequestError::StopEvents)
    }
}

pub struct EventsStopper(UnixStream);

impl EventsStopper {
    pub fn stop(&self) -> Result<(), RequestError> {
        self.0
            .shutdown(Shutdown::Both)
            .map_err(RequestError::StopEvents)
    }
}

impl Iterator for Events {
    type Item = Result<Result<WindowEvent, EventRefusal>, RequestError>;

    fn next(&mut self) -> Option<Self::Item> {
        for line in (&mut self.reader).lines() {
            let line = match line {
                Ok(line) => line,
                Err(error) => return Some(Err(RequestError::Events(error))),
            };
            match WindowEvent::parse(&line) {
                Ok(Some(event)) => return Some(Ok(Ok(event))),
                Ok(None) => {}
                Err(refusal) => return Some(Ok(Err(refusal))),
            }
        }
        None
    }
}

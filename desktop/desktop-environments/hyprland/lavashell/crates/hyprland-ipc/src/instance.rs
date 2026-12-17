// SPDX-License-Identifier: GPL-3.0-only
use crate::{Client, EventRefusal, InstanceError, RequestError, WindowAddress, WindowEvent};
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

    pub fn close_window(&self, address: WindowAddress) -> Result<(), RequestError> {
        let answer = self.request(&format!(
            "/dispatch hl.dsp.window.close({{ window = \"{}\" }})",
            address.selector()
        ))?;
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

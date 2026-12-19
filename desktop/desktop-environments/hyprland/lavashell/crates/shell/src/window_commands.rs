// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Instance, RequestError, WindowAddress};
use hyprland_shell_data::apps::DesktopId;
use lavashell::errors::message_chain;
use std::sync::mpsc::Receiver;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowCommand {
    Launch(DesktopId),
    Focus(WindowAddress),
    OpenLauncher,
    LogOut,
}

pub struct CommandLines {
    pub app_launch: String,
    pub launcher: String,
}

pub struct WindowCommands<'a> {
    pub instance: &'a Instance,
    pub command_lines: &'a CommandLines,
}

impl WindowCommands<'_> {
    pub fn carry_out_requested(&self, commands: Receiver<WindowCommand>) {
        for command in commands {
            if let Err(failure) = self.carry_out(&command) {
                log::warn!(
                    "{command:?} was not carried out: {}",
                    message_chain(failure)
                );
            }
        }
    }

    fn carry_out(&self, command: &WindowCommand) -> Result<(), RequestError> {
        let instance = self.instance;
        match command {
            WindowCommand::Launch(app) => {
                let line = format!("{} {}", self.command_lines.app_launch, app.file_name());
                instance.run_command(&line)?;
            }
            WindowCommand::Focus(window) => instance.focus_window(*window)?,
            WindowCommand::OpenLauncher => instance.run_command(&self.command_lines.launcher)?,
            WindowCommand::LogOut => instance.exit()?,
        }
        Ok(())
    }
}

// SPDX-License-Identifier: GPL-3.0-only
use hyprland_ipc::{Instance, RequestError, WindowAddress};
use hyprland_shell_data::apps::AppLaunch;
use lavashell::errors::message_chain;
use std::sync::mpsc::Receiver;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowCommand {
    Launch(AppLaunch),
    BringToFront(WindowAddress),
    Close(WindowAddress),
    LogOut,
}

pub struct CommandLines {
    /// Starts an app once the file name of its desktop entry is appended.
    pub app_launch: String,
    /// Starts an app once the path of its desktop entry is appended.
    pub file_launch: String,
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
            WindowCommand::Launch(AppLaunch::ById(app)) => {
                let line = format!("{} {}", self.command_lines.app_launch, app.file_name());
                instance.run_command(&line)?;
            }
            WindowCommand::Launch(AppLaunch::ByFile(file)) => {
                instance.run_command_on_file(&self.command_lines.file_launch, file)?;
            }
            WindowCommand::BringToFront(window) => instance.bring_window_to_front(*window)?,
            WindowCommand::Close(window) => instance.close_window(*window)?,
            WindowCommand::LogOut => instance.exit()?,
        }
        Ok(())
    }
}

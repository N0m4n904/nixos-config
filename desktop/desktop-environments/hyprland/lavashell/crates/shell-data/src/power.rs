// SPDX-License-Identifier: GPL-3.0-only
use futures_lite::{Stream, StreamExt};
use std::pin::pin;
use zbus::Connection;

// https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html (checked 2026-12-18)
#[zbus::proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait Login {
    fn reboot(&self, interactive: bool) -> zbus::Result<()>;
    fn power_off(&self, interactive: bool) -> zbus::Result<()>;
}

const ASK_FOR_AUTHORIZATION: bool = true;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerCommand {
    Reboot,
    PowerOff,
}

pub async fn obey(system: &Connection, commands: impl Stream<Item = PowerCommand>) {
    let login = match LoginProxy::new(system).await {
        Ok(login) => login,
        Err(failure) => {
            log::warn!("logind cannot be reached to reboot or power off: {failure}");
            return;
        }
    };
    let mut commands = pin!(commands);
    while let Some(command) = commands.next().await {
        let carried_out = match command {
            PowerCommand::Reboot => login.reboot(ASK_FOR_AUTHORIZATION).await,
            PowerCommand::PowerOff => login.power_off(ASK_FOR_AUTHORIZATION).await,
        };
        if let Err(failure) = carried_out {
            log::warn!("{command:?} was refused by logind: {failure}");
        }
    }
}

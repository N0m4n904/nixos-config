// SPDX-License-Identifier: GPL-3.0-only
use futures_lite::{Stream, StreamExt, future, stream};
use std::convert::Infallible;
use std::pin::{Pin, pin};
use zbus::message::Type;
use zbus::{Connection, MatchRule, MessageStream};

pub type Changes = Pin<Box<dyn Stream<Item = ()> + Send>>;

pub const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
pub const PROPERTIES_CHANGED: &str = "PropertiesChanged";

pub struct SignalRule {
    pub sender: Option<&'static str>,
    pub interface: &'static str,
    pub member: &'static str,
    pub path: Option<&'static str>,
    pub path_namespace: Option<&'static str>,
    pub first_argument_namespace: Option<&'static str>,
}

impl SignalRule {
    #[must_use]
    pub const fn new(interface: &'static str, member: &'static str) -> Self {
        Self {
            sender: None,
            interface,
            member,
            path: None,
            path_namespace: None,
            first_argument_namespace: None,
        }
    }

    #[must_use]
    pub const fn sent_by(mut self, sender: &'static str) -> Self {
        self.sender = Some(sender);
        self
    }

    #[must_use]
    pub const fn at(mut self, path: &'static str) -> Self {
        self.path = Some(path);
        self
    }

    #[must_use]
    pub const fn under(mut self, path_namespace: &'static str) -> Self {
        self.path_namespace = Some(path_namespace);
        self
    }

    #[must_use]
    pub const fn naming(mut self, first_argument_namespace: &'static str) -> Self {
        self.first_argument_namespace = Some(first_argument_namespace);
        self
    }

    fn match_rule(&self) -> zbus::Result<MatchRule<'static>> {
        let mut rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .interface(self.interface)?
            .member(self.member)?;
        if let Some(sender) = self.sender {
            rule = rule.sender(sender)?;
        }
        if let Some(path) = self.path {
            rule = rule.path(path)?;
        }
        if let Some(namespace) = self.path_namespace {
            rule = rule.path_namespace(namespace)?;
        }
        if let Some(namespace) = self.first_argument_namespace {
            rule = rule.arg0ns(namespace)?;
        }
        Ok(rule.build())
    }
}

pub async fn changes(connection: &Connection, rules: &[SignalRule]) -> zbus::Result<Changes> {
    let mut merged: Changes = Box::pin(stream::empty());
    for rule in rules {
        let signals = MessageStream::for_match_rule(rule.match_rule()?, connection, None).await?;
        let arrivals = signals.filter_map(|signal| match signal {
            Ok(_) => Some(()),
            Err(failure) => {
                log::warn!("a D-Bus signal could not be read: {failure}");
                None
            }
        });
        merged = Box::pin(stream::or(merged, arrivals));
    }
    Ok(merged)
}

pub async fn report_each_change<T: Clone + PartialEq>(
    changes: Changes,
    read: impl AsyncFnMut() -> T,
    report: impl Fn(T),
) {
    let no_commands = stream::pending::<Infallible>();
    serve(
        changes,
        no_commands,
        read,
        async |_, never| match never {},
        report,
    )
    .await;
}

pub async fn serve<T: Clone + PartialEq, C>(
    mut changes: Changes,
    commands: impl Stream<Item = C>,
    mut read: impl AsyncFnMut() -> T,
    mut obey: impl AsyncFnMut(&T, C),
    report: impl Fn(T),
) {
    let mut commands = pin!(commands);
    let mut reported = read().await;
    report(reported.clone());
    loop {
        let next_change = async { changes.next().await.map(|()| None) };
        let next_command = async { commands.next().await.map(Some) };
        match future::or(next_change, next_command).await {
            None => return,
            Some(Some(command)) => obey(&reported, command).await,
            Some(None) => {
                let current = read().await;
                if current != reported {
                    reported = current;
                    report(reported.clone());
                }
            }
        }
    }
}

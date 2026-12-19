// SPDX-License-Identifier: GPL-3.0-only
use super::agent::{self, AgentRequest};
use super::devices::{self, BluezObjectsProxy};
use super::session::{DeviceActivity, Session};
use super::{
    AdapterId, Bluetooth, BluetoothCommand, DeviceFailure, DeviceId, PairingPrompt, PromptKind,
};
use async_channel::Sender;
use async_executor::{LocalExecutor, Task};
use std::cell::RefCell;
use std::collections::BTreeMap;
use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};

#[zbus::proxy(interface = "org.bluez.Adapter1", default_service = "org.bluez")]
trait Adapter {
    fn start_discovery(&self) -> zbus::Result<()>;
    fn remove_device(&self, device: &ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_powered(&self, powered: bool) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_discoverable(&self, discoverable: bool) -> zbus::Result<()>;
}

#[zbus::proxy(interface = "org.bluez.Device1", default_service = "org.bluez")]
trait Device {
    fn pair(&self) -> zbus::Result<()>;
    fn cancel_pairing(&self) -> zbus::Result<()>;
    fn connect(&self) -> zbus::Result<()>;
    fn disconnect(&self) -> zbus::Result<()>;
    #[zbus(property)]
    fn adapter(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property)]
    fn paired(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn trusted(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_trusted(&self, trusted: bool) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_wake_allowed(&self, allowed: bool) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_blocked(&self, blocked: bool) -> zbus::Result<()>;
}

pub(super) enum Request {
    Command(BluetoothCommand),
    Agent(AgentRequest),
    Finished(FinishedCall),
    BluezStarted,
    BluezStopped,
}

pub(super) struct FinishedCall {
    device: DeviceId,
    activity: DeviceActivity,
    result: zbus::Result<()>,
}

pub(super) struct BluezAccess<'a> {
    system: &'a Connection,
    objects: BluezObjectsProxy<'static>,
    executor: &'a LocalExecutor<'static>,
    finished: Sender<FinishedCall>,
    session: RefCell<Session>,
    calls: RefCell<BTreeMap<DeviceId, Task<()>>>,
}

impl<'a> BluezAccess<'a> {
    pub(super) fn new(
        system: &'a Connection,
        objects: BluezObjectsProxy<'static>,
        executor: &'a LocalExecutor<'static>,
        finished: Sender<FinishedCall>,
    ) -> Self {
        Self {
            system,
            objects,
            executor,
            finished,
            session: RefCell::default(),
            calls: RefCell::default(),
        }
    }

    pub(super) async fn bluetooth(&self) -> Option<Bluetooth> {
        let objects = (self.objects.get_managed_objects().await)
            .inspect_err(|failure| log::warn!("the BlueZ objects cannot be read: {failure}"))
            .ok()?;
        let session = self.session.borrow();
        Some(Bluetooth {
            adapters: devices::adapters(objects, &session),
            prompt: session.prompt(),
        })
    }

    pub(super) async fn obey(&self, request: Request) {
        match request {
            Request::Command(command) => {
                let described = format!("{command:?}");
                if let Err(failure) = self.carry_out(command).await {
                    log::warn!("{described} cannot be carried out: {failure}");
                }
            }
            Request::Agent(request) => self.answer(request).await,
            Request::Finished(call) => self.settle(call),
            Request::BluezStarted => {
                self.session.borrow_mut().dismiss_prompt();
                self.register_agent().await;
            }
            Request::BluezStopped => self.session.borrow_mut().dismiss_prompt(),
        }
    }

    pub(super) async fn register_agent(&self) {
        if let Err(failure) = agent::register(self.system).await {
            log::warn!("the Bluetooth pairing agent cannot be registered: {failure}");
        }
    }

    async fn carry_out(&self, command: BluetoothCommand) -> zbus::Result<()> {
        match command {
            BluetoothCommand::SwitchAdapter { adapter, powered } => {
                self.adapter(&adapter).await?.set_powered(powered).await
            }
            BluetoothCommand::Discoverable {
                adapter,
                discoverable,
            } => {
                (self.adapter(&adapter).await?)
                    .set_discoverable(discoverable)
                    .await
            }
            BluetoothCommand::Scan { adapter } => {
                self.adapter(&adapter).await?.start_discovery().await
            }
            BluetoothCommand::Pair { device } => {
                self.start(device, DeviceActivity::Pairing);
                Ok(())
            }
            BluetoothCommand::CancelPair { device } => {
                self.refuse_pairing(&device);
                self.device(&device).await?.cancel_pairing().await
            }
            BluetoothCommand::ConfirmCode { device, confirmed } => {
                if confirmed {
                    let answer = self.session.borrow_mut().take_answer(&device);
                    send_answer(answer, true);
                } else {
                    self.refuse_pairing(&device);
                }
                Ok(())
            }
            BluetoothCommand::Connect { device } => {
                self.start(device, DeviceActivity::Connecting);
                Ok(())
            }
            BluetoothCommand::Disconnect { device } => {
                self.start(device, DeviceActivity::Disconnecting);
                Ok(())
            }
            BluetoothCommand::Forget { device } => self.forget(&device).await,
            BluetoothCommand::Trusted { device, trusted } => {
                self.device(&device).await?.set_trusted(trusted).await
            }
            BluetoothCommand::WakeAllowed { device, allowed } => {
                self.device(&device).await?.set_wake_allowed(allowed).await
            }
            BluetoothCommand::Blocked { device, blocked } => {
                self.device(&device).await?.set_blocked(blocked).await
            }
        }
    }

    fn start(&self, device: DeviceId, activity: DeviceActivity) {
        self.session.borrow_mut().begin(device.clone(), activity);
        let (system, finished) = (self.system.clone(), self.finished.clone());
        let id = device.clone();
        let call = self.executor.spawn(async move {
            let result = call_device(&system, &id, activity).await;
            let outcome = FinishedCall {
                device: id,
                activity,
                result,
            };
            if let Err(failure) = finished.send(outcome).await {
                log::debug!("a finished Bluetooth call is no longer awaited: {failure}");
            }
        });
        let mut calls = self.calls.borrow_mut();
        calls.retain(|_, running| !running.is_finished());
        drop(calls.insert(device, call));
    }

    fn settle(&self, call: FinishedCall) {
        let FinishedCall {
            device,
            activity,
            result,
        } = call;
        let current = self.session.borrow_mut().finish(&device, activity);
        match (result, activity) {
            (Ok(()), DeviceActivity::Pairing) if current => {
                self.start(device, DeviceActivity::Connecting);
            }
            (Ok(()), _) => {}
            (Err(failure), _) => {
                log::warn!("{activity:?} {device:?} failed: {failure}");
                let shown = match activity {
                    DeviceActivity::Pairing => Some(DeviceFailure::PairingFailed),
                    DeviceActivity::Connecting => Some(DeviceFailure::ConnectionFailed),
                    DeviceActivity::Disconnecting => None,
                };
                if let Some(shown) = shown.filter(|_| current) {
                    self.session.borrow_mut().fail(device, shown);
                }
            }
        }
    }

    fn refuse_pairing(&self, device: &DeviceId) {
        let answer = self.session.borrow_mut().stop_pairing(device);
        send_answer(answer, false);
    }

    async fn forget(&self, device: &DeviceId) -> zbus::Result<()> {
        self.session.borrow_mut().forget(device);
        let adapter = self.device(device).await?.adapter().await?;
        AdapterProxy::builder(self.system)
            .path(adapter)?
            .build()
            .await?
            .remove_device(&device.0)
            .await
    }

    async fn answer(&self, request: AgentRequest) {
        match request {
            AgentRequest::Confirm {
                device,
                code,
                answer,
            } => {
                let shown = PairingPrompt {
                    device,
                    code,
                    kind: PromptKind::Compare,
                };
                self.session.borrow_mut().ask(shown, Some(answer));
            }
            AgentRequest::Display { device, code } => {
                let shown = PairingPrompt {
                    device,
                    code,
                    kind: PromptKind::Type,
                };
                self.session.borrow_mut().ask(shown, None);
            }
            AgentRequest::Authorize { device, answer } => {
                send_answer(Some(answer), self.authorized(&device).await);
            }
            AgentRequest::Dismiss => self.session.borrow_mut().dismiss_prompt(),
        }
    }

    async fn authorized(&self, device: &DeviceId) -> bool {
        let pairing = self.session.borrow().activity(device) == Some(DeviceActivity::Pairing);
        let known = async {
            let proxy = self.device(device).await?;
            Ok::<bool, zbus::Error>(proxy.paired().await? || proxy.trusted().await?)
        };
        pairing
            || known.await.unwrap_or_else(|failure| {
                log::warn!("{device:?} cannot be checked for authorization: {failure}");
                false
            })
    }

    async fn adapter(&self, adapter: &AdapterId) -> zbus::Result<AdapterProxy<'static>> {
        AdapterProxy::builder(self.system)
            .path(adapter.0.clone())?
            .build()
            .await
    }

    async fn device(&self, device: &DeviceId) -> zbus::Result<DeviceProxy<'static>> {
        device_proxy(self.system, device).await
    }
}

async fn device_proxy(
    system: &Connection,
    device: &DeviceId,
) -> zbus::Result<DeviceProxy<'static>> {
    DeviceProxy::builder(system)
        .path(device.0.clone())?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

async fn call_device(
    system: &Connection,
    device: &DeviceId,
    activity: DeviceActivity,
) -> zbus::Result<()> {
    let proxy = device_proxy(system, device).await?;
    match activity {
        DeviceActivity::Pairing => proxy.pair().await,
        DeviceActivity::Connecting => proxy.connect().await,
        DeviceActivity::Disconnecting => proxy.disconnect().await,
    }
}

fn send_answer(answer: Option<Sender<bool>>, accepted: bool) {
    if let Some(Err(failure)) = answer.map(|answer| answer.try_send(accepted)) {
        log::debug!("BlueZ no longer waits for the answer: {failure}");
    }
}

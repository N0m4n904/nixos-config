// SPDX-License-Identifier: GPL-3.0-only
use crate::GlassLine;
use crate::writer::{GlassOrder, GlassPicture, WrittenGlass};
use lavashell::prelude::{Dp, Image, ImageFit, Modifier, State, Ui, UniqueId, Viewport};
use std::cell::RefCell;
use std::hash::Hash;
use std::rc::{Rc, Weak};
use std::sync::mpsc::Sender;

/// Lines of glass text in views. They are written on another thread, so a line keeps showing its
/// earlier text until the new one is ready.
#[derive(Clone)]
pub struct GlassLines {
    orders: Sender<GlassOrder>,
    slots: Rc<RefCell<Vec<Weak<Slot>>>>,
}

struct Slot {
    id: UniqueId,
    ordered: RefCell<Option<Ordered>>,
    shown: State<Option<GlassPicture>>,
}

#[derive(PartialEq)]
struct Ordered {
    line: GlassLine,
    wallpaper: Option<UniqueId>,
    viewport: Viewport,
}

impl GlassLines {
    #[must_use]
    pub fn new(orders: Sender<GlassOrder>) -> Self {
        Self {
            orders,
            slots: Rc::default(),
        }
    }

    pub fn show(&self, written: WrittenGlass) {
        let slots = self.slots.borrow();
        let slot = (slots.iter())
            .filter_map(Weak::upgrade)
            .find(|slot| slot.id == written.slot);
        drop(slots);
        if let Some(slot) = slot {
            slot.shown.set(Some(written.picture));
        }
    }

    /// Draws a line at its place on the surface and returns where its ink ends.
    pub fn compose(
        &self,
        ui: &mut Ui,
        key: impl Hash,
        line: GlassLine,
        wallpaper: Option<&Image>,
    ) -> Option<Dp> {
        let slot = ui.state(key, || self.open_slot()).peek();
        self.order(&slot, line, wallpaper, ui.viewport());
        let picture = slot.shown.get()?;
        let (size, ink_end) = (picture.size(), picture.ink_end());
        let at = Modifier::new().position(picture.corner);
        ui.image(picture.image, size, ImageFit::cover(), at);
        Some(ink_end)
    }

    fn open_slot(&self) -> Rc<Slot> {
        let slot = Rc::new(Slot {
            id: UniqueId::new(),
            ordered: RefCell::new(None),
            shown: State::new(None),
        });
        let mut slots = self.slots.borrow_mut();
        slots.retain(|slot| slot.strong_count() > 0);
        slots.push(Rc::downgrade(&slot));
        slot
    }

    fn order(&self, slot: &Slot, line: GlassLine, wallpaper: Option<&Image>, viewport: Viewport) {
        let wanted = Ordered {
            line,
            wallpaper: wallpaper.map(Image::id),
            viewport,
        };
        if slot.ordered.borrow().as_ref() == Some(&wanted) {
            return;
        }
        let order = GlassOrder {
            slot: slot.id.clone(),
            line: wanted.line.clone(),
            wallpaper: wallpaper.cloned(),
            viewport,
        };
        if self.orders.send(order).is_err() {
            log::error!("nobody writes the glass text any more");
        }
        *slot.ordered.borrow_mut() = Some(wanted);
    }
}

// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use lavashell::prelude::{InputEvent, Key, State};
use std::cell::RefCell;
use std::rc::Rc;
use zeroize::Zeroizing;

// Keys reach the scene from whichever lock surface has keyboard focus, so typing goes into one
// entry shared by every monitor; only the number of typed characters is ever shown.
#[derive(Clone)]
pub struct PasswordEntry {
    typed: Rc<RefCell<Zeroizing<String>>>,
    length: State<usize>,
}

impl Default for PasswordEntry {
    fn default() -> Self {
        Self {
            typed: Rc::default(),
            length: State::new(0),
        }
    }
}

impl PasswordEntry {
    pub fn edit(&self, event: &InputEvent) -> bool {
        let mut typed = self.typed.borrow_mut();
        match event {
            InputEvent::Text(text) => typed.extend(text.chars().filter(|c| !c.is_control())),
            InputEvent::Key {
                key: Key::Backspace,
                ..
            } => {
                let _removed = typed.pop();
            }
            InputEvent::Key {
                key: Key::Escape, ..
            } => typed.clear(),
            _ => return false,
        }
        self.length.set(typed.chars().count());
        true
    }

    pub fn typed(&self) -> Option<Zeroizing<String>> {
        let typed = self.typed.borrow();
        (!typed.is_empty()).then(|| typed.clone())
    }

    pub fn clear(&self) {
        self.typed.borrow_mut().clear();
        self.length.set(0);
    }

    pub fn length(&self) -> usize {
        self.length.get()
    }
}

// SPDX-License-Identifier: GPL-3.0-only
use super::*;

fn key(key: Key) -> InputEvent {
    InputEvent::Key { key, shift: false }
}

#[test]
fn typing_appends_and_backspace_removes_the_last_character() {
    let entry = PasswordEntry::default();
    assert!(entry.edit(&InputEvent::Text("hü".to_owned())));
    assert!(entry.edit(&InputEvent::Text("\tx".to_owned())));
    assert!(entry.edit(&key(Key::Backspace)));
    assert_eq!(entry.length(), 2);
    assert_eq!(entry.typed().as_deref().map(String::as_str), Some("hü"));
}

#[test]
fn escape_and_clear_forget_everything_typed() {
    let entry = PasswordEntry::default();
    assert!(entry.edit(&InputEvent::Text("secret".to_owned())));
    assert!(entry.edit(&key(Key::Escape)));
    assert_eq!(entry.typed(), None);
    assert!(entry.edit(&InputEvent::Text("again".to_owned())));
    entry.clear();
    assert_eq!((entry.typed(), entry.length()), (None, 0));
}

#[test]
fn other_keys_leave_the_entry_alone() {
    let entry = PasswordEntry::default();
    assert!(!entry.edit(&key(Key::Enter)));
    assert!(!entry.edit(&InputEvent::CapsLock(true)));
}

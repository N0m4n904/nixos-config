// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use std::cell::Cell;

fn scene_counting_leaves(leaves: &Rc<Cell<u32>>) -> UnlockScene {
    let counted = leaves.clone();
    let actions = SceneActions {
        check_password: Box::new(|_| Ok(())),
        leave: Box::new(move || counted.set(counted.get() + 1)),
    };
    UnlockScene::new(actions, Purpose::Unlock(SessionGlance::new(|_| {})))
}

#[test]
fn an_accepted_password_leaves_the_screen_at_once() {
    let leaves = Rc::new(Cell::new(0));
    scene_counting_leaves(&leaves).report(CheckOutcome::Accepted);
    assert_eq!(leaves.get(), 1);
}

#[test]
fn a_password_not_accepted_never_leaves_the_screen() {
    let leaves = Rc::new(Cell::new(0));
    let scene = scene_counting_leaves(&leaves);
    scene.report(CheckOutcome::Rejected);
    scene.report(CheckOutcome::Uncheckable);
    assert_eq!(leaves.get(), 0);
}

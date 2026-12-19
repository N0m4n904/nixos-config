// SPDX-License-Identifier: GPL-3.0-only
use hyprland_glass as glass;
use lavashell::prelude::*;
use std::cmp::Ordering;
use std::fmt::Display;

const PAGE_GAP: Dp = Dp::new(6.0);
const SLIDE_DISTANCE: Dp = Dp::new(296.0);

#[derive(Clone)]
pub struct Navigation<P: 'static> {
    pages: State<Vec<P>>,
    shown: usize,
}

impl<P: 'static> Navigation<P> {
    pub const fn new(pages: State<Vec<P>>, shown: usize) -> Self {
        Self { pages, shown }
    }

    pub fn open(&self, page: P) {
        let shown = self.shown;
        self.pages.update(|pages| {
            pages.truncate(shown + 1);
            pages.push(page);
        });
    }

    pub fn back(&self) {
        let shown = self.shown;
        self.pages.update(|pages| pages.truncate(shown.max(1)));
    }

    pub fn back_action(&self) -> impl FnMut() + 'static {
        let navigation = Self {
            pages: self.pages.clone(),
            shown: self.shown,
        };
        move || navigation.back()
    }
}

pub fn remembered<P: 'static>(ui: &mut Ui, root: impl FnOnce() -> P) -> State<Vec<P>> {
    ui.state("pages", || vec![root()])
}

pub fn shown_page<'a, P, S>(
    pages: &'a [P],
    resolve: impl Fn(&'a P) -> Option<S>,
) -> Option<(usize, S)> {
    (pages.iter().enumerate().rev())
        .find_map(|(depth, page)| resolve(page).map(|shown| (depth, shown)))
}

pub fn compose_sliding(ui: &mut Ui, depth: usize, page: impl FnOnce(&mut Ui)) {
    let shown_depth = ui.state("shown-depth", || depth);
    let entering_from = match depth.cmp(&shown_depth.peek()) {
        Ordering::Greater => SLIDE_DISTANCE,
        Ordering::Less => -SLIDE_DISTANCE,
        Ordering::Equal => Dp::ZERO,
    };
    shown_depth.set_if_changed(depth);
    let viewport = Modifier::new()
        .fill_max_width()
        .clip(Corners::all(Dp::ZERO));
    ui.column(viewport, |ui| {
        ui.key(depth, Modifier::new().fill_max_width(), |ui| {
            let slide = slide_in(ui, entering_from);
            let sliding = slide.map_or_else(Modifier::new, |slide| {
                Modifier::new().animated_offset(slide)
            });
            ui.column(sliding.fill_max_width().gap(PAGE_GAP), page);
        });
    });
}

fn slide_in(ui: &mut Ui, from: Dp) -> Option<Animation<Point>> {
    started_once(ui, Point::new(from, Dp::ZERO), |slide| {
        slide.animate_to(Point::new(Dp::ZERO, Dp::ZERO), glass::opening_motion())
    })
}

pub fn started_once<T: Animatable, E: Display>(
    ui: &mut Ui,
    from: T,
    start: impl FnOnce(&Animation<T>) -> Result<(), E>,
) -> Option<Animation<T>> {
    let remembered = ui.state("started-animation", || None::<Animation<T>>);
    if let Some(animation) = remembered.peek() {
        return Some(animation);
    }
    let animation = (ui.motion().animation(from))
        .inspect_err(|failure| log::warn!("a panel animation cannot be made: {failure}"))
        .ok()?;
    if let Err(failure) = start(&animation) {
        log::warn!("a panel animation cannot start: {failure}");
    }
    remembered.set(Some(animation.clone()));
    Some(animation)
}

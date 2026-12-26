// SPDX-License-Identifier: GPL-3.0-only
use crate::frost::{FrostSubject, Frosted};
use crate::letters::{Letters, LettersUndrawn};
use crate::lighting::{Behind, LettersUnlit, light};
use crate::relief::{Relief, ReliefSubject};
use crate::{Across, GlassLine};
use lavashell::errors::message_chain;
use lavashell::prelude::{Density, Dp, Image, Point, Px, Size, UniqueId, Viewport};
use num_traits::ToPrimitive;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Weak};

// How far the glass blurs the wallpaper.
const FROST: Dp = Dp::new(16.0);

/// A line to be written over a wallpaper that fills the viewport, or over black without one.
pub struct GlassOrder {
    pub(crate) slot: UniqueId,
    pub(crate) line: GlassLine,
    pub(crate) wallpaper: Option<Image>,
    pub(crate) viewport: Viewport,
}

pub struct WrittenGlass {
    pub(crate) slot: UniqueId,
    pub(crate) picture: GlassPicture,
}

#[derive(Clone)]
pub(crate) struct GlassPicture {
    pub image: Image,
    pub corner: Point,
    relief: Arc<Relief>,
    /// Keeps the blurred wallpaper for the next line over it.
    _frosted: Arc<Frosted>,
}

impl GlassPicture {
    pub fn size(&self) -> Size {
        Size::new(
            self.length(self.relief.width.into()),
            self.length(self.relief.height.into()),
        )
    }

    pub fn ink_end(&self) -> Dp {
        self.corner.x + self.length(f32::from(self.relief.ink_start) + self.relief.ink_width)
    }

    fn length(&self, pixels: f32) -> Dp {
        length(pixels, self.relief.subject.density)
    }
}

#[derive(Debug, thiserror::Error)]
enum LineUnwritten {
    #[error(transparent)]
    Undrawn(#[from] LettersUndrawn),
    #[error(transparent)]
    Unlit(#[from] LettersUnlit),
}

struct GlassWriter {
    letters: Letters,
    shown_reliefs: Vec<Weak<Relief>>,
    shown_frosts: Vec<Weak<Frosted>>,
}

pub fn write_orders(orders: Receiver<GlassOrder>, show: impl Fn(WrittenGlass)) {
    let mut writer = GlassWriter {
        letters: Letters::new(lavashell::system_fonts()),
        shown_reliefs: Vec::new(),
        shown_frosts: Vec::new(),
    };
    for order in orders {
        match writer.write(&order) {
            Ok(picture) => show(WrittenGlass {
                slot: order.slot,
                picture,
            }),
            Err(failure) => log::warn!(
                "“{}” cannot be written in glass: {}",
                order.line.text,
                message_chain(failure)
            ),
        }
    }
}

impl GlassWriter {
    fn write(&mut self, order: &GlassOrder) -> Result<GlassPicture, LineUnwritten> {
        let density = order.viewport.density;
        let size = pixels(order.line.style.size, density);
        let relief = self.relief(&order.line, density, size)?;
        let ink_start = match order.line.across {
            Across::InkStartsAt(left) => pixels(left, density),
            Across::InkCenteredAt(middle) => pixels(middle, density) - relief.ink_width / 2.0,
        };
        let corner = [
            ink_start.round() - f32::from(relief.ink_start),
            pixels(order.line.baseline, density).round() - f32::from(relief.baseline),
        ];
        let frosted = self.frosted(order)?;
        let image = light(&relief, &*frosted, corner, size)?;
        Ok(GlassPicture {
            image,
            corner: Point::new(length(corner[0], density), length(corner[1], density)),
            relief,
            _frosted: frosted,
        })
    }

    fn frosted(&mut self, order: &GlassOrder) -> Result<Arc<Frosted>, LettersUnlit> {
        let Viewport { size, density } = order.viewport;
        let subject = FrostSubject {
            wallpaper: order.wallpaper.as_ref().map(Image::id),
            viewport: order.viewport,
        };
        if let Some(frosted) = shown(&mut self.shown_frosts, |frosted| frosted.subject == subject) {
            return Ok(frosted);
        }
        let surface = [pixels(size.width, density), pixels(size.height, density)];
        let behind = match &order.wallpaper {
            Some(wallpaper) => Behind::new(wallpaper, surface)?,
            None => Behind::BLACK,
        };
        let softness = pixels(FROST, density);
        let frosted = Arc::new(Frosted::over(subject, &behind, surface, softness));
        self.shown_frosts.push(Arc::downgrade(&frosted));
        Ok(frosted)
    }

    fn relief(
        &mut self,
        line: &GlassLine,
        density: Density,
        size: f32,
    ) -> Result<Arc<Relief>, LettersUndrawn> {
        let subject = ReliefSubject {
            text: line.text.clone(),
            style: line.style,
            density,
        };
        if let Some(relief) = shown(&mut self.shown_reliefs, |relief| relief.subject == subject) {
            return Ok(relief);
        }
        let outline = (self.letters).outline(&subject.text, &subject.style, size)?;
        let relief = Arc::new(Relief::carve(subject, &outline, size)?);
        self.shown_reliefs.push(Arc::downgrade(&relief));
        Ok(relief)
    }
}

/// The first of the parts still in use that is wanted. Forgets the others nobody uses any more.
fn shown<T>(parts: &mut Vec<Weak<T>>, is_wanted: impl Fn(&T) -> bool) -> Option<Arc<T>> {
    parts.retain(|part| part.strong_count() > 0);
    (parts.iter().filter_map(Weak::upgrade)).find(|part| is_wanted(part))
}

fn pixels(length: Dp, density: Density) -> f32 {
    density.to_px(length).get().to_f32().unwrap_or(0.0)
}

fn length(pixels: f32, density: Density) -> Dp {
    density.to_dp(Px::new(f64::from(pixels)))
}

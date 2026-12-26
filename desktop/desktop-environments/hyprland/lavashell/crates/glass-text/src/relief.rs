// SPDX-License-Identifier: GPL-3.0-only
use crate::letters::LettersUndrawn;
use crate::plane::Plane;
use crate::{GlassStyle, distance};
use lavashell::prelude::Density;
use num_traits::ToPrimitive;
use tiny_skia::{FillRule, Mask, Path, Transform};

// The look of the glass, chosen on the design draft. Lengths are shares of the letter size.
const LARGE_LETTERS: f32 = 90.0;
const DOME_WIDTH: f32 = 0.075;
const DOME_SOFTNESS: f32 = 0.3;
const RIM_WIDTH: f32 = 0.0062;
const THINNEST_RIM: f32 = 0.55;
const RIM_LIGHT: f32 = 0.42;
const LIT_RIM_LIGHT: f32 = 0.7;
const FAR_RIM_LIGHT: f32 = 0.55;
const GLOW_WIDTH: f32 = 0.55;
const GLOW_LIGHT: f32 = 0.1;
const FAR_GLOW_LIGHT: f32 = 0.22;
const LIGHT_FROM: [f32; 2] = [-0.55, -0.83];
const INK_AT_TOP: f32 = 1.35;
const INK_AT_BOTTOM: f32 = 0.65;
const SHADOW_DARKNESS: f32 = 0.6;
const MARGIN: f32 = 0.12;
const SMALLEST_MARGIN: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub struct ReliefSubject {
    pub text: String,
    pub style: GlassStyle,
    pub density: Density,
}

/// The surface of glass letters, before anything is seen through them.
pub struct Relief {
    pub subject: ReliefSubject,
    pub width: u16,
    pub height: u16,
    pub ink_start: u16,
    pub ink_width: f32,
    pub baseline: u16,
    pub facets: Vec<Facet>,
}

/// What one pixel of the letters does to the light.
#[derive(Clone, Copy, Default)]
pub struct Facet {
    pub coverage: f32,
    pub lean: [f32; 2],
    pub ink: f32,
    pub shadow: f32,
}

struct Dome {
    coverage: Plane,
    depth: Plane,
    height: Plane,
    width: f32,
    rim: f32,
    top: f32,
    bottom: f32,
    ink_share: f32,
}

impl Relief {
    pub fn carve(
        subject: ReliefSubject,
        outline: &Path,
        size: f32,
    ) -> Result<Self, LettersUndrawn> {
        let ink = (outline.compute_tight_bounds()).ok_or(LettersUndrawn::NoInk)?;
        let whole = |length: f32| length.ceil().to_u16().ok_or(LettersUndrawn::TooLarge);
        let margin = whole(size * MARGIN + SMALLEST_MARGIN)?;
        let baseline = whole(-ink.top())?.saturating_add(margin);
        let width = whole(ink.width())?.saturating_add(2 * margin);
        let height = whole(ink.bottom())?
            .saturating_add(baseline)
            .saturating_add(margin);
        let detail: u16 = if size > LARGE_LETTERS { 2 } else { 3 };
        let scale = f32::from(detail);
        let placed = Transform::from_translate(f32::from(margin) - ink.left(), f32::from(baseline))
            .post_scale(scale, scale);
        let coverage = fill(
            outline,
            placed,
            width.checked_mul(detail).ok_or(LettersUndrawn::TooLarge)?,
            height.checked_mul(detail).ok_or(LettersUndrawn::TooLarge)?,
        )?;
        let dome = Dome::over(coverage, &subject.style, size * scale, scale);
        let facets: Vec<_> = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| dome.average_facet(x, y, detail))
            .collect();
        let facets = with_shadow(facets, width, height, size);
        Ok(Self {
            subject,
            width,
            height,
            ink_start: margin,
            ink_width: ink.width(),
            baseline,
            facets,
        })
    }
}

fn fill(
    outline: &Path,
    placed: Transform,
    width: u16,
    height: u16,
) -> Result<Plane, LettersUndrawn> {
    let mut mask = Mask::new(width.into(), height.into()).ok_or(LettersUndrawn::TooLarge)?;
    mask.fill_path(outline, FillRule::Winding, true, placed);
    let covered = mask.data();
    Ok(Plane::from_fn(width, height, |x, y| {
        let index = usize::from(y) * usize::from(width) + usize::from(x);
        f32::from(covered[index]) / f32::from(u8::MAX)
    }))
}

impl Dome {
    fn over(coverage: Plane, style: &GlassStyle, size: f32, scale: f32) -> Self {
        let depth = distance::to_outside(&coverage, |covered| covered > 0.5);
        let width = (size * DOME_WIDTH).min(depth.highest()).max(1.0);
        let height = depth
            .map(|depth| {
                let from_ridge = 1.0 - (depth / width).min(1.0);
                (1.0 - from_ridge.powi(2)).sqrt()
            })
            .blurred((width * DOME_SOFTNESS).max(1.0))
            .map(|height| height * width);
        let mut inked = (0..depth.height).filter(|&y| depth.row(y).iter().any(|&cell| cell > 0.0));
        let top = inked.next().unwrap_or(0);
        let bottom = inked.next_back().unwrap_or(top);
        Self {
            coverage,
            depth,
            height,
            width,
            rim: (size * RIM_WIDTH).max(THINNEST_RIM * scale),
            top: f32::from(top),
            bottom: f32::from(bottom),
            ink_share: style.ink_share,
        }
    }

    fn average_facet(&self, x: u16, y: u16, detail: u16) -> Facet {
        let parts = (0..detail).flat_map(|down| (0..detail).map(move |right| (right, down)));
        let sum = parts
            .map(|(right, down)| self.facet(x * detail + right, y * detail + down))
            .fold(Facet::default(), |sum, part| Facet {
                coverage: sum.coverage + part.coverage,
                lean: [
                    sum.lean[0] + part.lean[0] * part.coverage,
                    sum.lean[1] + part.lean[1] * part.coverage,
                ],
                ink: sum.ink + part.ink * part.coverage,
                shadow: 0.0,
            });
        if sum.coverage == 0.0 {
            return Facet::default();
        }
        Facet {
            coverage: sum.coverage / f32::from(detail * detail),
            lean: sum.lean.map(|lean| lean / sum.coverage),
            ink: sum.ink / sum.coverage,
            shadow: 0.0,
        }
    }

    fn facet(&self, x: u16, y: u16) -> Facet {
        let coverage = self.coverage.at(x, y);
        if coverage == 0.0 {
            return Facet::default();
        }
        let slope = |ahead: f32, behind: f32| (behind - ahead) / 2.0;
        let (right, down) = (x.saturating_add(1), y.saturating_add(1));
        let (left, up) = (x.saturating_sub(1), y.saturating_sub(1));
        let across = slope(self.height.at(right, y), self.height.at(left, y));
        let along = slope(self.height.at(x, down), self.height.at(x, up));
        let steepness = across.hypot(along);
        let length = steepness.hypot(1.0);
        Facet {
            coverage,
            lean: [across / length, along / length],
            ink: self.ink(
                self.depth.at(x, y),
                [across, along],
                steepness,
                f32::from(y),
            ),
            shadow: 0.0,
        }
    }

    fn ink(&self, depth: f32, slope: [f32; 2], steepness: f32, y: f32) -> f32 {
        let facing_light = if steepness > 0.0 {
            (slope[0] * LIGHT_FROM[0] + slope[1] * LIGHT_FROM[1]) / steepness
        } else {
            0.0
        };
        let (lit, far) = (facing_light.max(0.0), (-facing_light).max(0.0));
        let rim = (-0.5 * (depth / self.rim).powi(2)).exp()
            * (RIM_LIGHT + LIT_RIM_LIGHT * lit.powf(1.5) + FAR_RIM_LIGHT * far.powi(2));
        let glow = (-depth / (self.width * GLOW_WIDTH)).exp() * (GLOW_LIGHT + FAR_GLOW_LIGHT * far);
        let fall = ((y - self.top) / (self.bottom - self.top).max(1.0)).clamp(0.0, 1.0);
        let body = self.ink_share * (INK_AT_TOP + (INK_AT_BOTTOM - INK_AT_TOP) * fall);
        (body + glow + rim).min(1.0)
    }
}

fn with_shadow(facets: Vec<Facet>, width: u16, height: u16, size: f32) -> Vec<Facet> {
    let drop = (size * 0.012 + 1.0).round().to_u16().unwrap_or(0);
    let softness = f32::midpoint(size * 0.03, 1.0);
    let shadow = Plane::from_fn(width, height, |x, y| {
        (y.checked_sub(drop)).map_or(0.0, |y| {
            facets[usize::from(y) * usize::from(width) + usize::from(x)].coverage
        })
    })
    .blurred(softness);
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    places
        .zip(facets)
        .map(|((x, y), facet)| Facet {
            shadow: shadow.at(x, y) * SHADOW_DARKNESS,
            ..facet
        })
        .collect()
}

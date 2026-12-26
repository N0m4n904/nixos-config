// SPDX-License-Identifier: GPL-3.0-only
use crate::GlassStyle;
use harfrust::{Buffer, ShapeOptions, ShaperFont};
use lavashell_draw_fonts::{
    FaceStyle, FaceWeight, FontInstance, FontSet, GenericFamily, Slope, SystemFonts,
};
use num_traits::ToPrimitive;
use skrifa::GlyphId;
use skrifa::font::Font;
use skrifa::font::glyph::outline::{DrawMemory, DrawOptions, PathElement};
use std::collections::BTreeMap;
use tiny_skia::{Path, PathBuilder};

pub struct Letters {
    fonts: FontSet,
}

#[derive(Debug, thiserror::Error)]
pub enum LettersUndrawn {
    #[error("no sans-serif font is installed")]
    NoFont,
    #[error("the text has no visible letter")]
    NoInk,
    #[error("the letters are too large to draw")]
    TooLarge,
    #[error("the letters cannot be put in order")]
    Shape(#[source] harfrust::ShapeError),
    #[error("the outline of glyph {glyph} cannot be read")]
    Outline {
        glyph: u32,
        #[source]
        source: skrifa::font::Error,
    },
}

struct Pen {
    path: PathBuilder,
    x: f32,
    y: f32,
}

impl Letters {
    pub fn new(system_fonts: SystemFonts) -> Self {
        Self {
            fonts: FontSet::new(BTreeMap::new(), system_fonts),
        }
    }

    /// The outline of `text` with its baseline at 0.
    pub fn outline(
        &self,
        text: &str,
        style: &GlassStyle,
        pixels_per_em: f32,
    ) -> Result<Path, LettersUndrawn> {
        let font = self.font(style)?.font();
        let mut line = Buffer::new();
        line.push_str(text);
        line.guess_segment_properties();
        harfrust::shape(&ShaperFont::new(&font), &mut line, ShapeOptions::new())
            .map_err(LettersUndrawn::Shape)?;
        let scale = pixels_per_em / f32::from(font.units_per_em());
        let pixels = |units: i32| units.to_f32().unwrap_or(0.0) * scale;
        let tracking = style.tracking.get().to_f32().unwrap_or(0.0) * pixels_per_em;
        let mut path = PathBuilder::new();
        let mut advanced = 0.0;
        for (glyph, position) in line.glyph_infos().iter().zip(line.glyph_positions()) {
            let mut pen = Pen {
                path,
                x: advanced + pixels(position.x_offset),
                y: -pixels(position.y_offset),
            };
            for element in glyph_outline(&font, glyph.glyph_id, pixels_per_em)? {
                pen.draw(element);
            }
            path = pen.path;
            advanced += pixels(position.x_advance) + tracking;
        }
        path.finish().ok_or(LettersUndrawn::NoInk)
    }

    fn font(&self, style: &GlassStyle) -> Result<FontInstance, LettersUndrawn> {
        let weight = style.weight.get().to_f32();
        let wanted = FaceStyle {
            weight: weight.map_or(FaceWeight::NORMAL, FaceWeight::new),
            slope: Slope::Upright,
        };
        let lookup = (self.fonts).fallback(&[GenericFamily::SansSerif.name()], wanted);
        for failure in lookup.failures {
            log::warn!("{failure}");
        }
        lookup
            .found
            .into_iter()
            .next()
            .ok_or(LettersUndrawn::NoFont)
    }
}

impl Pen {
    fn draw(&mut self, element: PathElement) {
        let (left, baseline) = (self.x, self.y);
        let at = |x: f32, y: f32| (left + x, baseline - y);
        match element {
            PathElement::MoveTo { x, y } => {
                let (x, y) = at(x, y);
                self.path.move_to(x, y);
            }
            PathElement::LineTo { x, y } => {
                let (x, y) = at(x, y);
                self.path.line_to(x, y);
            }
            PathElement::QuadTo { cx0, cy0, x, y } => {
                let ((cx0, cy0), (x, y)) = (at(cx0, cy0), at(x, y));
                self.path.quad_to(cx0, cy0, x, y);
            }
            PathElement::CurveTo {
                cx0,
                cy0,
                cx1,
                cy1,
                x,
                y,
            } => {
                let ((cx0, cy0), (cx1, cy1), (x, y)) = (at(cx0, cy0), at(cx1, cy1), at(x, y));
                self.path.cubic_to(cx0, cy0, cx1, cy1, x, y);
            }
            PathElement::Close => self.path.close(),
        }
    }
}

fn glyph_outline(
    font: &Font,
    glyph: u32,
    pixels_per_em: f32,
) -> Result<Vec<PathElement>, LettersUndrawn> {
    let Some(outline) = font.outline_glyphs().get(GlyphId::new(glyph)) else {
        return Ok(Vec::new());
    };
    let mut elements = Vec::new();
    outline
        .draw(
            &DrawOptions::new().with_ppem(Some(pixels_per_em)),
            DrawMemory::default(),
            &mut elements,
        )
        .map(|_unhinted_metrics| elements)
        .map_err(|source| LettersUndrawn::Outline { glyph, source })
}

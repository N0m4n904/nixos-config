// SPDX-License-Identifier: GPL-3.0-only
//! The exact distance of every pixel inside a shape to the nearest pixel outside it, by the
//! lower envelope of parabolas (Felzenszwalb and Huttenlocher, "Distance Transforms of Sampled
//! Functions", <https://doi.org/10.4086/toc.2012.v008a019>, checked 2026-12-26).
use crate::plane::Plane;

// Farther than any two pixels of a plane are from each other, squared.
const UNREACHED: f32 = 1e10;

struct Parabola {
    vertex: f32,
    height: f32,
    lowest_from: f32,
}

pub fn to_outside(shape: &Plane, is_inside: impl Fn(f32) -> bool) -> Plane {
    let seeds = shape.map(|cell| if is_inside(cell) { UNREACHED } else { 0.0 });
    let columns: Vec<_> = (0..seeds.width)
        .map(|x| squared_distances(&seeds.column(x)))
        .collect();
    let along_columns = Plane::from_fn(seeds.width, seeds.height, |x, y| {
        columns[usize::from(x)][usize::from(y)]
    });
    let rows: Vec<_> = (0..seeds.height)
        .map(|y| squared_distances(&along_columns.row(y)))
        .collect();
    Plane::from_fn(seeds.width, seeds.height, |x, y| {
        rows[usize::from(y)][usize::from(x)].sqrt()
    })
}

impl Parabola {
    fn crossing(&self, vertex: f32, height: f32) -> f32 {
        f32::midpoint(vertex, self.vertex) + (height - self.height) / (2.0 * (vertex - self.vertex))
    }
}

fn squared_distances(heights: &[f32]) -> Vec<f32> {
    let mut envelope: Vec<Parabola> = Vec::new();
    for (vertex, &height) in places().zip(heights) {
        let hides = |last: &mut Parabola| last.crossing(vertex, height) <= last.lowest_from;
        while envelope.pop_if(hides).is_some() {}
        let lowest_from =
            (envelope.last()).map_or(f32::NEG_INFINITY, |last| last.crossing(vertex, height));
        envelope.push(Parabola {
            vertex,
            height,
            lowest_from,
        });
    }
    let mut lowest = 0;
    (places().zip(heights))
        .map(|(place, _)| {
            while (envelope.get(lowest + 1)).is_some_and(|next| next.lowest_from < place) {
                lowest += 1;
            }
            let Parabola { vertex, height, .. } = envelope[lowest];
            (place - vertex).powi(2) + height
        })
        .collect()
}

fn places() -> impl Iterator<Item = f32> {
    (0..=u16::MAX).map(f32::from)
}

#[cfg(test)]
mod tests;

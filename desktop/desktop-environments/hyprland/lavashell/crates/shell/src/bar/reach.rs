// SPDX-License-Identifier: GPL-3.0-only
/// How far the bar runs out of its right part to the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BarReach {
    RightPart,
    Clock,
    Whole,
}

//! A ball screwed round a helix tighter than itself, about a tilted axis.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    super::ball_screwed_round_a_tight_helix::build_on(
        1.0,
        (2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0),
        (1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0),
    )
}

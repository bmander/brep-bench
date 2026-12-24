//! The ball screwed round a helix tighter than itself, ten times larger.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    super::super::swept::ball_screwed_round_a_tight_helix::build_on(
        10.0,
        (1.0, 0.0, 0.0),
        (0.0, 0.0, 1.0),
    )
}

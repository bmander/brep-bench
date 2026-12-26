//! The spline bar screwed through a rod, ten times larger.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    super::super::swept::spline_bar_screwed_through_rod::build_scaled(10.0)
}

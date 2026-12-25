//! A block 40 × 30 × 30 centred on the origin, bored down from the top at (−3, 0) and up from the
//! bottom at (3, 0) by a ball-ended drill of radius 5, the balls' centres at (−3, 0, g/2) and
//! (3, 0, −g/2), g = 8 ± `step`: just open into one another or just apart. Each drill is one solid
//! of revolution, its meridian the ball's quarter and the shank's side, running past the face it
//! enters by; each bore is its own cut.
use crate::params::param;
use crate::solids::boolean::cut;
use crate::solids::p;
use crate::solids::singular::turned;
use crate::solids::swept::{Meridian, Piece};
use crate::Refusal;
use brep_kernel::{make_box_brep, BrepSolid};
use std::f64::consts::{FRAC_PI_2, PI};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (connected, step) = (param("connected", 1.0), param("step", 0.01));
    let g = 8.0 + (1.0 - 2.0 * connected) * step;
    let block = make_box_brep(p(-20.0, -15.0, -15.0), 40.0, 30.0, 30.0)?;
    // the shank's top, from the ball's centre: 5 past the block's face
    let top = 20.0 - 0.5 * g;
    let drill = Meridian(vec![
        Piece::Arc { centre: [0.0, 0.0], radius: 5.0, start: -FRAC_PI_2, end: 0.0 },
        Piece::Line { from: [5.0, 0.0], to: [5.0, top] },
        Piece::Line { from: [5.0, top], to: [0.0, top] },
    ]);
    let down = drill.upright_solid(p(-3.0, 0.0, 0.5 * g))?;
    // the other is its reflection in the origin: for a solid of revolution, the half turn about y
    let up = turned(&down, p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0), PI, p(0.0, 0.0, 0.0))?;
    Ok(cut(&cut(&block, &down)?, &up)?)
}

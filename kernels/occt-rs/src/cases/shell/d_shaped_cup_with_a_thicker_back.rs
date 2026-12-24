//! A D-shaped cup shelled inward, open at its top, with its own thickness on the round wall, the
//! flat back and the floor (`MakeOffset` with offsets set per face).

use crate::helpers::{box_corners, common, cylinder, face_through};
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_offset::make_offset::MakeOffset;
use occt_offset::{JoinType, OffsetMode};
use occt_topo::Shape;

const RADIUS: f64 = 20.0;
const HEIGHT: f64 = 30.0;
const BACK: f64 = -12.0;
const WALL: f64 = 3.0;
const BACK_WALL: f64 = 4.0;
const FLOOR: f64 = 5.0;

pub fn build() -> Result<Shape, Refusal> {
    let round = cylinder(Ax2::from_pnt_d(Pnt::new(0.0, 0.0, 0.0), D::Z), RADIUS, HEIGHT)?;
    let keep = box_corners(
        Pnt::new(BACK, -2.0 * RADIUS, -1.0),
        Pnt::new(2.0 * RADIUS, 2.0 * RADIUS, HEIGHT + 1.0),
    )?;
    let cup = common(&round, &keep)?;

    let top = face_through(&cup, Pnt::new(0.0, 0.0, HEIGHT))?;
    let back = face_through(&cup, Pnt::new(BACK, 0.0, 0.5 * HEIGHT))?;
    let floor = face_through(&cup, Pnt::new(0.0, 0.0, 0.0))?;

    let mut maker = MakeOffset::new();
    maker.initialize(
        &cup,
        -WALL,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Intersection,
        false,
        false,
    );
    maker.add_face(&top);
    maker.set_offset_on_face(&back, -BACK_WALL);
    maker.set_offset_on_face(&floor, -FLOOR);
    maker.make_thick_solid();
    if !maker.is_done() {
        return Err(format!("MakeOffset declined the D-shaped cup: {:?}", maker.error()).into());
    }
    Ok(maker.shape().clone())
}

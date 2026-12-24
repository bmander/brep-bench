use crate::helpers::*;
use crate::Refusal;
use occt_geom::Surface;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let disk = drilled(&cyl_z((0.0, 0.0, 0.0), 10.0, 6.0)?, 4.0, 0.0, 4.0, -1.0, 7.0)?;
    let wall = face_through(&disk, Pnt::new(4.0, 4.0, 3.0))?;
    // A normal face offset changes radius. For a lateral move take the bore off
    // with defeaturing and cut its own cylinder back at the translated axis.
    let (Some(surf), loc) = bt::surface(&wall) else {
        return Err("the bore has no surface".into());
    };
    let Surface::Cylinder(cyl) = &*surf else {
        return Err("the bore is not a cylinder".into());
    };
    let mut center = *cyl.position().location();
    center.transform(&loc.transformation());
    let radius = cyl.radius();
    let shift = 2.0 + (2.0 * param_f64("breakout", 1.0) - 1.0) * param_f64("step", 1.0);
    drilled(
        &defeature(&disk, &[wall])?,
        center.x() + shift,
        center.y(),
        radius,
        -1.0,
        7.0,
    )
}

//! All translations at which two skew rounded boxes meet: {p : A ∩ (p + B) ≠ ∅} = A ⊕ (−B), the kernel's exact
//! Minkowski sum of the two grown boxes. B is centrally symmetric about the origin, so −B = B.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_offset::JoinType;
use occt_prim::api::MakeBox;
use occt_topo::Shape;

/// The box with full sides `dx`, `dy`, `dz` along `x`, `y` and their cross product, centered on the origin.
fn centered_box(x: Dir, y: Dir, dx: f64, dy: f64, dz: f64) -> Result<Shape, Refusal> {
    let z = x.crossed(&y)?;
    let corner = Pnt::new(
        -0.5 * (dx * x.x() + dy * y.x() + dz * z.x()),
        -0.5 * (dx * x.y() + dy * y.y() + dz * z.y()),
        -0.5 * (dx * x.z() + dy * y.z() + dz * z.z()),
    );
    let axes = Ax2::new(corner, z, x)?;
    Ok(MakeBox::from_axes(axes, dx, dy, dz).solid()?.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let p = centered_box(
        Dir::new(1.0, 0.0, 0.0)?,
        Dir::new(0.0, 1.0, 0.0)?,
        8.0,
        6.0,
        4.0,
    )?;
    let q = centered_box(
        Dir::new(1.0, 8.0, -4.0)?,
        Dir::new(8.0, 1.0, 4.0)?,
        5.0,
        3.0,
        2.0,
    )?;
    let a = offset_solid(&p, 1.0, JoinType::Arc)?;
    let b = offset_solid(&q, 0.5, JoinType::Arc)?;
    Ok(occt_offset::minkowski_sum(&a, &b).map_err(|e| Refusal(e.to_string()))?)
}

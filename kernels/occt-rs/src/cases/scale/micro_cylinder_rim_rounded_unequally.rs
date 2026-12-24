use crate::helpers::*;
use crate::Refusal;
use occt_fillet::BlendSection;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 0.05;
const HEIGHT: f64 = 0.1;

pub fn build() -> Result<Shape, Refusal> {
    let cyl = cylinder_z(RADIUS, HEIGHT)?;
    let tol = 1e-9 * HEIGHT;
    let rim = edge_with_midpoint(&cyl, |p| (p.z() - HEIGHT).abs() < tol && (p.x().hypot(p.y()) - RADIUS).abs() < tol)?;
    // 1 in across the top, 3 down the side: the quarter ellipse is the elliptic section.
    let top = face_through(&cyl, Pnt::new(0.0, 0.0, HEIGHT))?;
    section_blend(&cyl, &rim, BlendSection::Elliptic, 0.01, 0.03, Some(&top))
}

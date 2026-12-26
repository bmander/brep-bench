use crate::helpers::*;
use crate::Refusal;
use occt_fillet::BlendSection;
use occt_gp::Pnt;
use occt_topo::Shape;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;

pub fn build() -> Result<Shape, Refusal> {
    let cyl = cylinder_z(RADIUS, HEIGHT)?;
    let tol = 1e-9 * HEIGHT;
    let rim = edge_with_midpoint(&cyl, |p| (p.z() - HEIGHT).abs() < tol && (p.x().hypot(p.y()) - RADIUS).abs() < tol)?;
    section_blend(&cyl, &rim, BlendSection::Conic { rho: 0.5 }, 2.0, 2.0, None)
}

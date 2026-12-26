use crate::helpers::*;
use crate::Refusal;
use occt_fillet::BlendSection;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_from_origin(20.0, 10.0, 10.0)?;
    let edge = edge_with_midpoint(&block, |p| (p.x() - 20.0).abs() < 1e-9 && (p.z() - 10.0).abs() < 1e-9)?;
    section_blend(&block, &edge, BlendSection::Conic { rho: 0.5 }, 3.0, 3.0, None)
}

//! A thin blade from z = 0 to z = 60: the rectangle 40 × 0.4 centred on the z axis, turned about it
//! right-handed by 6° for every unit of height, a whole turn in all, its corners on four helices.
//!
//! The loft from the rectangle at z = 0 to the same rectangle at z = 60 along the four helices
//! through their corners.
use crate::solids::{p, polygon};
use crate::Refusal;
use brep_kernel::{helix_sample_points, interpolate_curve, loft_profile_brep_on_guides, BrepSolid, NurbsCurve, Vec3};

const CORNERS: [[f64; 2]; 4] = [[20.0, -0.2], [20.0, 0.2], [-20.0, 0.2], [-20.0, -0.2]];

fn helix([x, y]: [f64; 2]) -> Result<NurbsCurve, Refusal> {
    let radius = x.hypot(y);
    let (points, at) = helix_sample_points(p(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0),
        Some(Vec3::new(1.0, 0.0, 0.0)), radius, radius, 60.0, 1.0, y.atan2(x), false)?;
    Ok(interpolate_curve(&points, 5, &at)?)
}

pub fn build() -> Result<BrepSolid, Refusal> {
    let section = |z: f64| polygon(&CORNERS.map(|[x, y]| p(x, y, z)));
    let guides = CORNERS.iter().map(|corner| helix(*corner)).collect::<Result<Vec<_>, _>>()?;
    Ok(loft_profile_brep_on_guides(&section(0.0)?, &section(60.0)?, &guides)?)
}

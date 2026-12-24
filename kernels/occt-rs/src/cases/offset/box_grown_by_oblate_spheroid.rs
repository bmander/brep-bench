//! A box grown by an oblate spheroid, by an affine change of coordinates.

use crate::helpers::*;
use crate::Refusal;
use occt_projapprox::brep_convert::gtransform;
use occt_gp::{GTrsf, Mat, Pnt, XYZ};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    // A linear map distributes over a Minkowski sum. Stretch z first so
    // the required spheroid becomes a ball, then undo the stretch.
    let block = box_corners(Pnt::new(-6.0, -4.0, -3.75), Pnt::new(6.0, 4.0, 3.75))?;
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(&block, 3.0, 1e-7, OffsetMode::Skin, true, false, JoinType::Arc, false);
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the stretched box".into());
    }
    let flatten = GTrsf::from_mat(
        Mat::new(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0 / 3.0),
        XYZ::new(0.0, 0.0, 0.0),
    );
    let flat = gtransform(maker.shape(), &flatten)?;
    if flat.is_null() {
        return Err("the general transform of the grown box failed".into());
    }
    Ok(flat)
}

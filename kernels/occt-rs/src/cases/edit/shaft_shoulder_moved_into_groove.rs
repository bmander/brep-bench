//! Move a stepped shaft's shoulder down onto its toroidal groove.

use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let blank = fuse(&cyl_z((0.0, 0.0, -10.0), 10.0, 14.0)?, &cyl_z((0.0, 0.0, 4.0), 6.0, 6.0)?)?;
    let shaft = cut(&blank, &torus(Ax2::default(), 10.0, 2.0)?)?;
    // The shoulder's outward normal is +z: moving it down 4 is an offset of -4. The stem is
    // extended to meet it, and the groove's upper half and the wall above it are trimmed away.
    let shoulder = face_through(&shaft, Pnt::new(0.0, 8.0, 4.0))?;
    move_faces(&shaft, &[(shoulder, -4.0)])
}

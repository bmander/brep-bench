//! A block cut by a sealed room, tunnel, pocket, groove, notch and step, hollowed with sharp joins.
use crate::solids::p;
use crate::solids::shell::less;
use crate::Refusal;
use brep_kernel::{make_box_brep, offset_shell_closed, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let mut body = make_box_brep(p(0.0, 0.0, 0.0), 16.0, 12.0, 10.0)?;
    for ([x0, y0, z0], [x1, y1, z1]) in [
        ([2.0, 7.0, 3.0], [5.0, 10.0, 6.0]),      // room
        ([-1.0, 3.0, 2.0], [17.0, 5.0, 4.0]),    // tunnel
        ([7.0, 2.0, 2.0], [9.0, 6.0, 11.0]),     // pocket
        ([11.0, -1.0, 7.0], [13.0, 13.0, 11.0]), // groove
        ([-1.0, -1.0, 6.0], [3.0, 4.0, 11.0]),  // notch
        ([12.0, 8.0, -1.0], [17.0, 13.0, 4.0]),  // step
    ] {
        let tool = make_box_brep(p(x0, y0, z0), x1 - x0, y1 - y0, z1 - z0)?;
        body = less(&body, &tool)?;
    }
    Ok(offset_shell_closed(&body, 1.0)?.solid)
}

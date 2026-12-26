use crate::helpers::*;
use crate::sweep::ring_sector;
use crate::Refusal;
use occt_topo::Shape;

fn sleeve(a: f64, b: f64, start: f64) -> Result<Shape, Refusal> {
    let tube = drilled(&cyl_z((0.0, 0.0, 0.0), b, 12.0)?, 0.0, 0.0, a, -1.0, 13.0)?;
    cut(&tube, &ring_sector(a - 1.0, b + 1.0, 3.0, 9.0, start, start + 60.0)?)
}

pub fn build() -> Result<Shape, Refusal> {
    let shift = (1.0 - 2.0 * param_f64("open_port", 1.0)) * param_f64("shift", 0.001).to_degrees();
    fuse(&sleeve(8.0, 11.0, 0.0)?, &sleeve(11.0, 14.0, 60.0 + shift)?)
}

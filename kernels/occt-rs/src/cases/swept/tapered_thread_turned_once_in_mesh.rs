//! A short tapered worm thread turned once in mesh.
//!
//! occt-envelope's thread sweep: every face, edge and corner of the thread at its contact with the
//! gear in closed form, and the parts of its first and last poses that move inward and outward,
//! sewn along the curves they share and trimmed where they cross each other.

use crate::Refusal;
use occt_envelope::hob_taper::TaperedWorm;
use occt_envelope::sweep_thread;
use occt_envelope::thread_sweep::ThreadSweep;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let sweep = ThreadSweep {
        worm: TaperedWorm {
            axis_y: 30.0,
            axis_z: 6.0,
            lead_per_radian: 1.0,
            r_pitch: 6.0,
            taper_angle: 5f64.to_radians(),
            below: 2.5,
            above: 2.5,
            half_width: PI / 2.0,
            flank_angle: 20f64.to_radians(),
            x0: 30.0,
            x1: 40.0,
        },
        teeth: 30,
        t0: 0.0,
        t1: 2.0 * PI,
    };
    Ok(sweep_thread(&sweep)?)
}

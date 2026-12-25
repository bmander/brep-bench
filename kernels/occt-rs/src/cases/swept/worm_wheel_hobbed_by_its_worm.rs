//! A worm wheel hobbed by its worm.
//!
//! occt-envelope's hob: the thread is a screw's, so seen from the wheel it is a rack slid along
//! its axis while the wheel turns, and each tooth space is bounded by the flanks carried to their
//! contact, the tip edges' paths and the tip cylinder's torus, all closed-form, trimmed against
//! the exact cut set (the blank less every pose of the thread).

use crate::Refusal;
use occt_envelope::hob::{Hob, Worm};
use occt_envelope::sweep_hob;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let hob = Hob {
        worm: Worm {
            axis_y: 40.0,
            axis_z: 0.0,
            // a right-hand thread of lead 2π: turning it by α moves it by α along its axis
            lead_per_radian: 1.0,
            r_root: 7.5,
            r_tip: 12.5,
            r_pitch: 10.0,
            half_width: PI / 2.0,
            flank_angle: 20f64.to_radians(),
            x0: -20.0,
            x1: 20.0,
        },
        teeth: 30,
        blank: vec![[0.0, -6.0], [32.0, -6.0], [32.0, 6.0], [0.0, 6.0]],
        t0: 0.0,
        t1: 60.0 * PI,
    };
    Ok(sweep_hob(&hob)?)
}

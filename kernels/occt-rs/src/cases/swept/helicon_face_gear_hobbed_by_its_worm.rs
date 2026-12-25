//! A helicon face gear hobbed by its worm.
//!
//! occt-envelope's hob, as for the worm wheel. It refuses this gear for now: across the ring the
//! flanks' contact with the gear runs off to infinity (the flank's normal turns square to the
//! line of centres), and where that curve meets the tip edge the flank's sheet has to be blown up
//! at a point to meet the edge's path.

use crate::Refusal;
use occt_envelope::hob::{Hob, Worm};
use occt_envelope::sweep_hob;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let hob = Hob {
        worm: Worm {
            axis_y: 30.0,
            axis_z: 10.0,
            lead_per_radian: 1.0,
            r_root: 7.5,
            r_tip: 12.5,
            r_pitch: 10.0,
            half_width: PI / 2.0,
            flank_angle: 20f64.to_radians(),
            x0: 0.0,
            x1: 52.0,
        },
        teeth: 30,
        blank: vec![[40.0, -6.0], [52.0, -6.0], [52.0, 2.0], [40.0, 2.0]],
        t0: 0.0,
        t1: 60.0 * PI,
    };
    Ok(sweep_hob(&hob)?)
}

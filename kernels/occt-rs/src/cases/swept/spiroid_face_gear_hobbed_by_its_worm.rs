//! A spiroid face gear hobbed by its tapered worm.
//!
//! occt-envelope's hob for a worm on a cone: the thread's flanks at their contact with the gear, its
//! tip edges' paths and its tip's, in closed form, trimmed against the ring.

use crate::Refusal;
use occt_envelope::hob_taper::{TaperedHob, TaperedWorm};
use occt_envelope::sweep_tapered_hob;
use occt_topo::Shape;
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let hob = TaperedHob {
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
            x0: 0.0,
            x1: 52.0,
        },
        teeth: 30,
        blank: vec![[40.0, -9.0], [52.0, -9.0], [52.0, -1.7], [40.0, -0.3]],
        t0: 0.0,
        t1: 60.0 * PI,
    };
    Ok(sweep_tapered_hob(&hob)?)
}

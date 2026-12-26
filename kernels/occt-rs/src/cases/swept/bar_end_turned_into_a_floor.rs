//! A floor cut by a leaning bar's flat end, turned.

use crate::helpers::{extrude, polygon_face};
use crate::sweep::{ring_sector, turn, turned};
use crate::Refusal;
use occt_gp::{Ax1, Pnt, Vec3, D};
use occt_solidsweep::{sweep_cut, Motion};
use occt_topo::Shape;

const ORIGIN: (f64, f64, f64) = (10.0, 0.0, 0.0);
const LENGTH: f64 = 3.0;
const HALF_WIDTH: f64 = 2.0;
const DEPTH: f64 = 3.0;
const START: f64 = -140.0;
const STOP: f64 = 140.0;

pub fn build() -> Result<Shape, Refusal> {
    let lean = 20.0_f64.to_radians();
    let twist = 5.0_f64.to_radians();
    let u = (lean.cos(), 0.0, -lean.sin());
    let v = (0.0, 1.0, 0.0);
    let n = (lean.sin(), 0.0, lean.cos());
    let (s, c) = twist.sin_cos();

    let pq = [
        (0.0, -HALF_WIDTH),
        (LENGTH, -HALF_WIDTH),
        (LENGTH, HALF_WIDTH),
        (0.0, HALF_WIDTH),
    ];
    let corners: Vec<Pnt> = pq
        .iter()
        .map(|&(p, q)| {
            let a = p * c - q * s;
            let b = p * s + q * c;
            Pnt::new(
                ORIGIN.0 + a * u.0 + b * v.0,
                ORIGIN.1 + a * u.1 + b * v.1,
                ORIGIN.2 + a * u.2 + b * v.2,
            )
        })
        .collect();
    let end = polygon_face(&corners)?;
    let prism = extrude(
        end.as_shape(),
        Vec3::new(DEPTH * n.0, DEPTH * n.1, DEPTH * n.2),
    )?;
    let oz = Ax1::from_d(D::Z);
    let bar = turn(&prism, oz, START)?;
    Ok(sweep_cut(
        &ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?,
        &bar,
        &Motion::turn(oz),
        0.0,
        (STOP - START).to_radians(),
    )?)
}

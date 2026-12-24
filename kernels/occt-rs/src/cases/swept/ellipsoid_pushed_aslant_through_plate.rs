//! An ellipsoid pushed aslant wholly through a plate.

use crate::helpers::{box_corners, sphere};
use crate::sweep::{cut_all, plane, slid, split_solid};
use crate::Refusal;
use occt_projapprox::brep_convert::{gtransform, nurbs_convert};
use occt_gp::{GTrsf, Mat, Pnt, XYZ};
use occt_topo::Shape;

const CENTRE: (f64, f64, f64) = (-2.0, -1.5, -4.0);
const SEMI: (f64, f64, f64) = (3.0, 2.0, 1.5);
const PUSH: (f64, f64, f64) = (4.0, 3.0, 12.0);

pub fn build() -> Result<Shape, Refusal> {
    let unit_ball = sphere(Pnt::new(0.0, 0.0, 0.0), 1.0)?;
    let cut_plane = plane(
        (0.0, 0.0, 0.0),
        (PUSH.0 / SEMI.0, PUSH.1 / SEMI.1, PUSH.2 / SEMI.2),
    )?;
    let ball = split_solid(&unit_ball, &[cut_plane])?;
    let stretch = GTrsf::from_mat(
        Mat::new(
            SEMI.0, 0.0, 0.0, 0.0, SEMI.1, 0.0, 0.0, 0.0, SEMI.2,
        ),
        XYZ::new(CENTRE.0, CENTRE.1, CENTRE.2),
    );
    let ellipsoid = gtransform(&ball, &stretch)?;
    let raw_swept = slid(&ellipsoid, PUSH, &[])?;
    let mut swept = Vec::with_capacity(raw_swept.len());
    for piece in &raw_swept {
        swept.push(nurbs_convert(piece)?);
    }
    let plate = box_corners(Pnt::new(-15.0, -15.0, 0.0), Pnt::new(15.0, 15.0, 4.0))?;
    cut_all(&plate, &swept)
}

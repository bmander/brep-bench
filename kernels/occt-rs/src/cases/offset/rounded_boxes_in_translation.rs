//! All translations at which two skew rounded boxes meet.

use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_offset::JoinType;
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The convex hull of `points`, sewn from its planar faces.
fn hull(points: &[[f64; 3]]) -> Result<Shape, Refusal> {
    let eps = 1e-9;
    let n = points.len();
    let mut seen: Vec<Vec<usize>> = Vec::new();
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for i in 0..n {
        for j in (i + 1)..n {
            for k in (j + 1)..n {
                let mut normal = cross(sub(points[j], points[i]), sub(points[k], points[i]));
                let size = dot(normal, normal).sqrt();
                if size < eps {
                    continue;
                }
                normal = [normal[0] / size, normal[1] / size, normal[2] / size];
                let sides: Vec<f64> = points.iter().map(|&p| dot(normal, sub(p, points[i]))).collect();
                let max_s = sides.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let min_s = sides.iter().copied().fold(f64::INFINITY, f64::min);
                if max_s > eps && min_s < -eps {
                    continue;
                }
                if max_s > eps {
                    normal = [-normal[0], -normal[1], -normal[2]];
                }
                let on: Vec<usize> = (0..n).filter(|&m| sides[m].abs() <= eps).collect();
                if seen.contains(&on) {
                    continue;
                }
                seen.push(on.clone());
                let mut middle = [0.0; 3];
                for &m in &on {
                    for a in 0..3 {
                        middle[a] += points[m][a];
                    }
                }
                let inv = 1.0 / (on.len() as f64);
                middle = [middle[0] * inv, middle[1] * inv, middle[2] * inv];
                let u_raw = sub(points[on[0]], middle);
                let u_len = dot(u_raw, u_raw).sqrt();
                let u = [u_raw[0] / u_len, u_raw[1] / u_len, u_raw[2] / u_len];
                let v = cross(normal, u);
                let angle = |m: usize| {
                    let d = sub(points[m], middle);
                    dot(d, v).atan2(dot(d, u))
                };
                let mut ring = on;
                ring.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
                let pts: Vec<Pnt> = ring
                    .iter()
                    .map(|&m| Pnt::new(points[m][0], points[m][1], points[m][2]))
                    .collect();
                sewing.add(polygon_face(&pts)?.as_shape())?;
            }
        }
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("sewing made no shell of the hull".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    // Both cores are centrally symmetric. Their Minkowski sum is the
    // convex hull of the pairwise vertex sums. The two growth radii add.
    let mut points = Vec::with_capacity(64);
    for x in [-4.0, 4.0] {
        for y in [-3.0, 3.0] {
            for z in [-2.0, 2.0] {
                for u in [-2.5, 2.5] {
                    for v in [-1.5, 1.5] {
                        for w in [-1.0, 1.0] {
                            points.push([
                                x + (u + 8.0 * v + 4.0 * w) / 9.0,
                                y + (8.0 * u + v - 4.0 * w) / 9.0,
                                z + (-4.0 * u + 4.0 * v - 7.0 * w) / 9.0,
                            ]);
                        }
                    }
                }
            }
        }
    }
    let core = hull(&points)?;
    grown(&core, 1.5)
}

fn grown(solid: &Shape, distance: f64) -> Result<Shape, Refusal> {
    let mut maker = occt_offset::MakeOffsetShape::new();
    maker.perform_by_join(
        solid,
        distance,
        1e-7,
        occt_offset::OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err(Refusal(format!(
            "MakeOffsetShape declined to grow the hull by {distance}: {:?}",
            maker.make_offset().error()
        )));
    }
    Ok(maker.shape().clone())
}

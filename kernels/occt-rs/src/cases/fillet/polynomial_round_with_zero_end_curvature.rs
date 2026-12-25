use crate::helpers::*;
use crate::Refusal;
use occt_fillet::BlendSection;
use occt_gp::Pnt;
use occt_topo::Shape;

/// Bernstein coefficients of the polynomial with power coefficients `c` (degree `c.len() - 1`).
fn bernstein(c: &[f64]) -> Vec<f64> {
    let n = c.len() - 1;
    let binom = |n: usize, k: usize| (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64);
    (0..=n).map(|i| (0..=i).map(|k| binom(i, k) / binom(n, k) * c[k]).sum()).collect()
}

pub fn build() -> Result<Shape, Refusal> {
    let block = box_from_origin(10.0, 8.0, 6.0)?;
    let edge = edge_with_midpoint(&block, |p| (p.x() - 10.0).abs() < 1e-9 && p.y().abs() < 1e-9)?;
    let bottom = face_through(&block, Pnt::new(5.0, 0.0, 3.0))?;
    // X(t) = t - 9/5 t^5 + 2t^6 - 4/7 t^7, Y(t) = 2t^3 - t^4; (x, y) = (10 - 3X(1) + 3X(t), 3Y(t)).
    let xc = [0.0, 1.0, 0.0, 0.0, 0.0, -9.0 / 5.0, 2.0, -4.0 / 7.0];
    let yc = [0.0, 0.0, 0.0, 2.0, -1.0, 0.0, 0.0, 0.0];
    let x1: f64 = xc.iter().sum();
    // In contact coordinates the section is (1 - X/X(1), Y): setback 3X(1) along y = 0, 3 up x = 10.
    let poles = bernstein(&xc)
        .into_iter()
        .zip(bernstein(&yc))
        .map(|(x, y)| (1.0 - x / x1, y))
        .collect();
    section_blend(&block, &edge, BlendSection::Bezier { poles, weights: None }, 3.0 * x1, 3.0, Some(&bottom))
}

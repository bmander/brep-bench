//! A trefoil built as a closed circular pipe on exact rational sextic arcs.

use crate::sweep::sewn;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_geom::{BezierCurve, Circle, Curve, GeomCurve, HCurve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

#[derive(Clone, Copy)]
struct C(f64, f64);

impl C {
    fn mul(self, o: C) -> C {
        C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn conj(self) -> C {
        C(self.0, -self.1)
    }
    fn pow(self, n: usize) -> C {
        (0..n).fold(C(1.0, 0.0), |acc, _| acc.mul(self))
    }
    fn scale(self, k: f64) -> C {
        C(self.0 * k, self.1 * k)
    }
    fn add(self, o: C) -> C {
        C(self.0 + o.0, self.1 + o.1)
    }
    fn expi(t: f64) -> C {
        C(t.cos(), t.sin())
    }
}

fn comb(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
}

fn segment(a: f64, b: f64) -> Result<HCurve, Refusal> {
    // For linear complex Z from exp(ia/2) to exp(ib/2), exp(it)=Z/conj(Z).
    // Multiply the given trefoil by |Z|^6 to obtain homogeneous polynomials.
    // Coefficient i of Z^m * conj(Z)^(6-m) in degree-six Bernstein form:
    let u = C::expi(0.5 * a);
    let v = C::expi(0.5 * b);
    let power = |m: usize, i: usize| -> C {
        let lo = (i + m).saturating_sub(6);
        let hi = m.min(i);
        let mut sum = C(0.0, 0.0);
        for j in lo..=hi {
            let term = u
                .pow(m - j)
                .mul(v.pow(j))
                .mul(u.conj().pow(6 - m - i + j))
                .mul(v.conj().pow(i - j))
                .scale(comb(m, j) * comb(6 - m, i - j));
            sum = sum.add(term);
        }
        sum.scale(1.0 / comb(6, i))
    };
    let mut poles = Vec::with_capacity(7);
    let mut weights = Vec::with_capacity(7);
    for i in 0..7 {
        let xy = power(5, i).scale(40.0);
        let z = power(6, i);
        let w = 5.0 * power(3, i).0 - 3.0 * z.1;
        poles.push(Pnt::new(xy.0 / w, xy.1 / w, 30.0 * z.0 / w));
        weights.push(w);
    }
    Ok(Arc::new(Curve::Bezier(BezierCurve::new_rational(poles, weights)?)))
}

fn sheet(curve: &HCurve) -> Result<Shape, Refusal> {
    // The initial circle's seam follows the Frenet normal. Adjacent spans
    // then have matching rims, including the last and first.
    let d = curve.d2(0.0)?;
    let axis = Ax2::new(d.p, Dir::from_vec(d.d1)?, Dir::from_vec(d.d2)?)?;
    let circle: HCurve = Arc::new(Curve::Circle(Circle::new(axis, 1.0)?));
    let profile = MakeWire::from_edges(&[MakeEdge::curve(&circle)?.edge()?.clone()])?
        .wire()?
        .clone();
    let spine = MakeWire::from_edges(&[MakeEdge::curve(curve)?.edge()?.clone()])?
        .wire()?
        .clone();
    let mut pipe = MakePipeShell::new(&spine);
    pipe.set_mode_frenet(true)?;
    pipe.set_max_degree(14);
    pipe.set_max_segments(100);
    pipe.set_tolerance(1e-8, 1e-8, 1e-8);
    pipe.add(profile.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the trefoil arc".into());
    }
    Ok(pipe.shape().clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let step = PI / 6.0;
    let mut sheets = Vec::with_capacity(12);
    for i in 0..12 {
        sheets.push(sheet(&segment(i as f64 * step, (i + 1) as f64 * step)?)?);
    }
    sewn(&sheets)
}

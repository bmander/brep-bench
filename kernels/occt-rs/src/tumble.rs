//! The tumbling-torus cases of `swept/`: a torus turned about a vertical line while seen from a
//! frame turning about a second, oblique line, one parameter driving both.
//!
//! occt-envelope's canal sweep: the torus is the set within r of its tube's circle, so the
//! swept solid is the circle's swept surface thickened by r. Its raw boundary (the two offset
//! sheets and the end poses' half-tubes) is trimmed along its self-crossings against the exact
//! swept set and built as one B-rep with shared edges.

use crate::Refusal;
use occt_envelope::canal::{CanalTool, CircleSpine};
use occt_envelope::{sweep_canal, sweep_canal_boolean, CompoundMotion, Op};
use occt_topo::Shape;

/// The cases' common description: the torus centred at `centre` (axis z, tube-centre radius 1,
/// tube radius `r`), turned by `ka`·t about the line through (2, 0, 0) along z, then by `kb`·t
/// about the line through q = (0, h cos ℓ, h sin ℓ) along u = (cos α, sin α cos ℓ, sin α sin ℓ),
/// for t from `deg0` to `deg1` degrees.
#[allow(clippy::too_many_arguments)]
pub fn tumble(centre: [f64; 3], r: f64, lean_deg: f64, alpha_deg: f64, h: f64, ka: f64, kb: f64, deg0: f64, deg1: f64) -> Result<Shape, Refusal> {
    let (l, a) = (lean_deg.to_radians(), alpha_deg.to_radians());
    let q = [0.0, h * l.cos(), h * l.sin()];
    let u = [a.cos(), a.sin() * l.cos(), a.sin() * l.sin()];
    let tool = CanalTool { spine: CircleSpine { centre, axis: [0.0, 0.0, 1.0], radius: 1.0 }, r };
    let motion = CompoundMotion::new().turn([2.0, 0.0, 0.0], [0.0, 0.0, 1.0], ka).turn(q, u, kb);
    Ok(sweep_canal(&tool, &motion, deg0.to_radians(), deg1.to_radians())?)
}

/// Which set operation [`crossed`] applies to the crossed pair.
pub enum Crossed {
    Union,
    Intersection,
    /// The forward sweep less the reverse one.
    Difference,
}

/// The crossed pair of the cases `swept/tumbling-torus-crossed-*`: the forward and reverse
/// sweeps (second turn by −t and by +t), combined by `op` directly on their exact envelopes.
// 0.7071 is the cases' own number, not 1/√2
#[allow(clippy::approx_constant)]
pub fn crossed(op: Crossed) -> Result<Shape, Refusal> {
    let (l, a) = (45.0_f64.to_radians(), 20.0_f64.to_radians());
    let q = [0.0, 0.7071 * l.cos(), 0.7071 * l.sin()];
    let u = [a.cos(), a.sin() * l.cos(), a.sin() * l.sin()];
    let tool = CanalTool { spine: CircleSpine { centre: [3.0, 0.0, 2.0], axis: [0.0, 0.0, 1.0], radius: 1.0 }, r: 0.22 };
    let ma = CompoundMotion::new().turn([2.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.7).turn(q, u, -1.0);
    let mb = CompoundMotion::new().turn([2.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.7).turn(q, u, 1.0);
    let (t0, t1) = (-100.0_f64.to_radians(), 100.0_f64.to_radians());
    let op = match op {
        Crossed::Union => Op::Fuse,
        Crossed::Intersection => Op::Common,
        Crossed::Difference => Op::Cut,
    };
    Ok(sweep_canal_boolean((&tool, &ma, t0, t1), (&tool, &mb, t0, t1), op)?)
}

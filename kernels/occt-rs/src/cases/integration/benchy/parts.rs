//! #3DBenchy's small parts: the chimney, the steering wheel on the dashboard, the stern drain,
//! the stern rod holder with its rounds and bore, and the two bow hawsepipes with their proud
//! bosses.

use super::{creases, hull_side, natural};
use crate::helpers::*;
use crate::Refusal;
use occt_geom::GeomSurface;
use occt_gp::{Ax2, Dir, Pnt, Vec3};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

type V3 = [f64; 3];

fn pnt(p: V3) -> Pnt {
    Pnt::new(p[0], p[1], p[2])
}

fn dir(d: V3) -> Result<Dir, Refusal> {
    Ok(Dir::new(d[0], d[1], d[2])?)
}

fn axes_at(o: V3, z: V3) -> Result<Ax2, Refusal> {
    Ok(Ax2::from_pnt_dir(pnt(o), dir(z)?))
}

/// The chimney's outer body (cone with a 2° taper, 0.3 rounds into its 3.5 collar and its top at
/// z = 48) and its bore (r = 1.5 from z = 37 up through the top).
pub(super) fn chimney() -> Result<(Shape, Shape), Refusal> {
    let alpha = 2.0_f64.to_radians();
    let (sa, ca, ta) = (alpha.sin(), alpha.cos(), alpha.tan());
    let (r0, z0, rf) = (2.75, 37.0, 0.3);
    let c_bot = (3.2, 45.3);
    // Concave fillet center lies 0.3 outside the cone and 2*rf = 0.6 from c_bot.
    // Solve (r(z) - c_bot.0)^2 + (z - c_bot.1)^2 = (2*rf)^2 where r(z) = r0 + (z - z0)*ta + rf/ca.
    let r_at = |z: f64| r0 + (z - z0) * ta + rf / ca;
    let (mut lo, mut hi) = (44.0, 45.3);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        let d2 = (r_at(mid) - c_bot.0).powi(2) + (mid - c_bot.1).powi(2);
        if d2 > (2.0 * rf).powi(2) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let c_in = (r_at(0.5 * (lo + hi)), 0.5 * (lo + hi));
    let p_cone = (c_in.0 - rf * ca, c_in.1 + rf * sa);
    let p_mid = (0.5 * (c_in.0 + c_bot.0), 0.5 * (c_in.1 + c_bot.1));
    let z_foot = 37.5;
    let r_foot = r0 + (z_foot - z0) * ta;
    let segs = [
        MeridianSeg::Line((0.0, z_foot), (r_foot, z_foot)),
        MeridianSeg::Line((r_foot, z_foot), p_cone),
        MeridianSeg::Arc {
            center: c_in,
            radius: rf,
            start: p_cone,
            end: p_mid,
            ccw: false,
        },
        MeridianSeg::Arc {
            center: c_bot,
            radius: rf,
            start: p_mid,
            end: (3.5, 45.3),
            ccw: true,
        },
        MeridianSeg::Line((3.5, 45.3), (3.5, 47.7)),
        MeridianSeg::Arc {
            center: (3.2, 47.7),
            radius: rf,
            start: (3.5, 47.7),
            end: (3.2, 48.0),
            ccw: true,
        },
        MeridianSeg::Line((3.2, 48.0), (0.0, 48.0)),
        MeridianSeg::Line((0.0, 48.0), (0.0, z_foot)),
    ];
    let outer = translate(&revolve_meridian(&segs, TAU)?, -4.0, 0.0, 0.0)?;
    let bore = cyl_z((-4.0, 0.0, 37.0), 1.5, 12.0)?;
    Ok((outer, bore))
}

/// The steering wheel on the dashboard: an outer cylinder (r = 5, 1.5 thick, centered 0.75 behind
/// the dashboard plane) with a 0.5 deep recess (r = 3.5) and a flush center hub (r = 1.25).
pub(super) fn wheel() -> Result<Shape, Refusal> {
    let o = [6.62208360095, 0.0, 19.688920575];
    let f = [0.996917333733, 0.0, -0.0784590957279];
    let at = |t: f64| [o[0] + t * f[0], o[1] + t * f[1], o[2] + t * f[2]];
    let outer = cylinder(axes_at(o, f)?, 5.0, 1.5)?;
    let recess = cylinder(axes_at(at(-0.5), f)?, 3.5, 1.0)?;
    let hub = cylinder(axes_at(o, f)?, 1.25, 0.6)?;
    fuse(&cut(&outer, &recess)?, &hub)
}

/// The stern drain hole: r = 1 along -x from (-20, 0, 1.6) out through the transom.
pub(super) fn drain() -> Result<Shape, Refusal> {
    cylinder(axes_at([-20.0, 0.0, 1.6], [-1.0, 0.0, 0.0])?, 1.0, 10.0)
}

/// The stern rod holder fused onto `boat`, its foot rounded to 0.2 and its r = 1 bore drilled
/// 8.0 deep.
pub(super) fn add_rod_holder(boat: Shape) -> Result<Shape, Refusal> {
    let top = [-27.1342410404, 0.0, 12.4748357747];
    let up = [-0.280456549967, 0.0, 0.95986672178];
    let at = |t: f64| [top[0] + t * up[0], top[1] + t * up[1], top[2] + t * up[2]];
    let h = 7.0;
    let cyl = cylinder(axes_at(at(-h), up)?, 1.75, h)?;
    let top_rim = creases(&cyl, false, |p| {
        let d = (p.x() - top[0]) * up[0] + (p.z() - top[2]) * up[2];
        d.abs() < 1e-4
    })?;
    let outer = fillet_edges(&cyl, &top_rim, 0.1)?;
    let s = fuse(&boat, &outer)?;
    let foot = creases(&s, true, |p| {
        p.x() < -24.0 && p.y().abs() < 2.1 && p.z() > 8.4 && p.z() < 11.5
    })?;
    let s = fillet_edges(&s, &foot, 0.2)?;
    let bore = cylinder(axes_at(at(-8.0), up)?, 1.0, 9.0)?;
    cut(&s, &bore)
}

/// The two bow hawsepipes: on each side of the bow, the hull patch inside r = 2.75 thickened 0.30
/// proud of the hull, fused to `boat`, and bored through at r = 2.0.
pub(super) fn add_hawsepipes(mut boat: Shape) -> Result<Shape, Refusal> {
    for sign in [1.0, -1.0] {
        let loc = [20.6648034707, sign * 1.084281048, 21.4208480721];
        let ax_d = [FRAC_1_SQRT_2, sign * 0.698401123334, -0.110615871041];
        let ax = axes_at(loc, ax_d)?;
        let side_surf = hull_side(sign)?;
        let d1 = side_surf.d1(0.88, 0.68)?;
        let n = d1.d1u.crossed(&d1.d1v);
        let outward = n.dot(&Vec3::new(ax_d[0], ax_d[1], ax_d[2])) > 0.0;
        let patch_clip = common(&natural(&side_surf)?, &cylinder(ax, 2.75, 12.0)?)?;
        let ex = Explorer::find(&patch_clip, ShapeEnum::Face);
        if !ex.more() {
            return Err(Refusal("hawsepipe hull clip gave no face".into()));
        }
        let patch = ex.current().clone();
        let (below, above) = if outward { (1.0, 0.3) } else { (0.3, 1.0) };
        let boss = thicken_both_sides(&patch, below, above)?;
        boat = fuse(&boat, &boss)?;
        let bore = cylinder(ax, 2.0, 15.0)?;
        boat = cut(&boat, &bore)?;
    }
    Ok(boat)
}

//! cargo run --release --example analytical_benchy -- [search_intervals] [view.ppm|-] [topology_dir] [source_uncertainty_mm] [align-insets]
//! Use "sections" instead of the view filename for interactive queries.
//! Read x y z dx dy dz, one line per query, on standard input.
//! Analytical sweep probe. Uses the integration boat without modifying
//! its construction. Pass align-insets to align parallel inset planes on a copy.
//! The optional view is ray cast from the charts.
#[path = "../src/cases/integration/benchy.rs"]
mod benchy;
#[allow(dead_code)]
#[path = "../src/sketch.rs"]
mod sketch;
use cad_kernel::{
    geom::tolerance,
    swept::degree::{self, Envelope},
    trajectory::Trajectory,
    util::{self, space::*},
};
use std::{
    f64::consts::*,
    io::Write,
    time::Instant,
};

fn main() -> Result<(), String> {
    // SOLVENT_BREP_TIME prints the wall and processor times of each phase.
    let _ = cad_kernel::Context::from_vars(|k| std::env::var_os(k)).set_default();
    let now = Instant::now();
    let b = if let Some(file) = std::env::var_os("BENCHY_SOURCE") {
        let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        cad_kernel::swept::dump::read(&text)?
    } else {
        benchy::build()?
    };
    if let Some(file) = std::env::var_os("BENCHY_DUMP") {
        let text = cad_kernel::swept::dump::write(&b)?;
        std::fs::write(file, text).map_err(|e| e.to_string())?;
    }
    let check = b.check(tolerance(b.size()));
    eprintln!(
        "boat {:?} {} faces {} edges. Source check {:?}",
        now.elapsed(),
        b.faces().len(),
        b.edges().len(),
        check
    );
    check.map_err(|e| format!("invalid sweep source {e:?}"))?;
    let allowance = std::env::args()
        .nth(4)
        .map_or(Ok(0.), |s| s.parse::<f64>())
        .map_err(|e| e.to_string())?;
    let b = match std::env::args().nth(5).as_deref() {
        None => b,
        Some("align-insets") => degree::align_insets(b, allowance)?,
        Some(_) => return Err("expected align-insets".into()),
    };
    if let Some(file) = std::env::var_os("BENCHY_DUMP") {
        std::fs::write(file, cad_kernel::swept::dump::write(&b)?).map_err(|e| e.to_string())?;
    }
    let (turns, offset) = match std::env::var("BENCHY_MOTION") {
        Err(std::env::VarError::NotPresent) => ([TAU, PI, FRAC_PI_2], 0.),
        Err(e) => return Err(e.to_string()),
        Ok(value) => parse_motion(&value)?,
    };
    eprintln!(
        "Rotation (degrees) {:?}, control 2 Y offset {offset} mm",
        turns.map(f64::to_degrees)
    );
    let path = Trajectory::bezier_tumble(
        [0., 0., 15.],
        [
            [0., 0., 15.],
            [80., 0., 15.],
            [120., 80. + offset, 75.],
            [200., 80., 75.],
        ],
        turns,
    )?;
    if let Some(dir) = std::env::args().nth(3).filter(|s| s != "-") {
        supports(&dir, &b, &path).map_err(|e| e.to_string())?;
    }
    let n = std::env::args().nth(1).map_or(192, |x| x.parse().unwrap());
    let view = std::env::args().nth(2).filter(|s| s != "-");
    let envelope = || Envelope::new(&b, &path, [0., 1.], n)?.with_source_uncertainty(allowance);
    if view.as_deref() == Some("sections") {
        let env = envelope()?;
        for line in std::io::stdin().lines() {
            let v = line
                .map_err(|e| e.to_string())?
                .split_whitespace()
                .map(|s| s.parse::<f64>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            let &[x, y, z, a, b, c] = v.as_slice() else {
                return Err("expected x y z dx dy dz".into());
            };
            let hits = env.section([x, y, z], [a, b, c])?;
            println!("{} intervals", hits.len() / 2);
            for h in hits {
                println!("{h:?}");
            }
        }
        return Ok(());
    }
    let (paths, net) = degree::tracing::trims(&b, &path, n, allowance)?;
    if let Some(dir) = std::env::args().nth(3).filter(|s| s != "-") {
        export_topology(&net, &dir).map_err(|e| e.to_string())?;
    }
    let arcs = paths.len();
    let mut count = 0;
    let mut gap: f64 = 0.;
    let mut file = std::io::BufWriter::new(std::io::stdout());
    writeln!(
        file,
        "arc,kind,x,y,z,source1,t1,source2,t2,gap,u1,v1,u2,v2,nx1,ny1,nz1,nx2,ny2,nz2,tx,ty,tz"
    )
    .map_err(|e| e.to_string())?;
    for (arcs, points) in paths.iter().enumerate() {
        for &s in points {
            let [a, b] = s.sides;
            let [x, y, z] = s.point;
            let d = norm(sub(a.point, b.point));
            gap = gap.max(d);
            writeln!(
                    file,
                    "{arcs},{:?},{x},{y},{z},\"{:?}\",{},\"{:?}\",{},{d},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    s.kind, a.generator, a.args[2], b.generator, b.args[2],a.args[0],a.args[1],b.args[0],b.args[1],a.normal[0],a.normal[1],a.normal[2],b.normal[0],b.normal[1],b.normal[2],s.tangent[0],s.tangent[1],s.tangent[2]
                )
                .map_err(|e|e.to_string())?;
        }
        count += points.len();
    }
    eprintln!("{arcs} traces, {count} points, largest gap {gap} mm");
    eprintln!("Elapsed including boat and diagnostics {:?}", now.elapsed());
    if let Some(file) = view {
        render(&envelope()?, &file)?;
    }
    Ok(())
}

fn parse_motion(value: &str) -> Result<([f64; 3], f64), String> {
    let error = "BENCHY_MOTION expects three finite angles (degrees) and a control Y offset (mm)";
    let parts = value
        .split(',')
        .map(|x| x.trim().parse::<f64>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| error)?;
    let &[a, b, c, y] = parts.as_slice() else {
        return Err(error.into());
    };
    if !parts.iter().all(|x| x.is_finite()) {
        return Err(error.into());
    }
    Ok(([a, b, c].map(f64::to_radians), y))
}

fn render(env: &Envelope, file: &str) -> Result<(), String> {
    let now = Instant::now();
    let (w, h) = (1080usize, 600usize);
    let forward = unit([0.0, 1., -0.47]);
    let right = [1., 0., 0.];
    let down = cross(forward, right);
    let screen = |i, j| {
        add(
            [94., 40., 45.],
            scale(
                add(
                    scale(right, i as f64 - w as f64 / 2.),
                    scale(down, j as f64 - h as f64 / 2.),
                ),
                0.249,
            ),
        )
    };
    let rows = util::par::indices(h, |j| {
        (0..w)
            .map(|i| {
                let p = screen(i, j);
                let mut shift = 0.;
                for _ in 0..3 {
                    let q = add(p, scale(right, shift));
                    match env.section(q, forward) {
                        Ok(v) => return v.first().copied(),
                        Err(e) => {
                            eprintln!("unresolved {i} {j} {e}");
                            shift += 0.001;
                        }
                    }
                }
                None
            })
            .collect::<Vec<_>>()
    });
    eprintln!("draw {:?}", now.elapsed());
    let mut used = std::collections::BTreeMap::new();
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for j in 0..h {
        for i in 0..w {
            let Some(hit) = rows[j][i] else {
                out.extend([239, 244, 249]);
                continue;
            };
            *used.entry(hit.generator).or_insert(0usize) += 1;
            let mut ao = 0.;
            for r in [2isize, 4, 10, 21, 45] {
                for (di, dj) in [
                    (r, 0),
                    (0, r),
                    (-r, 0),
                    (0, -r),
                    (r, r),
                    (r, -r),
                    (-r, r),
                    (-r, -r),
                ] {
                    if let Some(Some(q)) = rows
                        .get((j as isize + dj) as usize)
                        .and_then(|r| r.get((i as isize + di) as usize))
                    {
                        let d = sub(q.point, hit.point);
                        ao += dot(hit.normal, unit(d)).max(0.) / 40.;
                    }
                }
            }
            let n = hit.normal;
            let light = unit([-0.35, -0.43, 0.85]);
            let l = (0.44
                + 0.48 * dot(n, light).max(0.)
                + 0.15 * (-dot(n, forward)).max(0.)
                + 0.23 * dot(n, unit(sub(light, forward))).max(0.).powi(28))
                * (1. - 0.92 * ao);
            let rgb = {
                match hit.generator {
                    degree::Generator::Start(_) | degree::Generator::End(_) => [242., 167., 81.],
                    degree::Generator::Face(_) => [72., 184., 179.],
                    _ => [102., 141., 201.],
                }
            };
            out.extend(rgb.map(|c| (c * l) as u8));
        }
    }
    for (g, c) in used {
        eprintln!("{g:?} {c}")
    }
    std::fs::write(file, out).map_err(|e| e.to_string())
}

fn export_topology(net: &degree::Network, dir: &str) -> std::io::Result<()> {
    use std::io::BufWriter;
    let dir = std::path::Path::new(dir);
    std::fs::create_dir_all(dir)?;
    let create = |name: &str| std::fs::File::create(dir.join(name)).map(BufWriter::new);
    let mut f = create("vertices.csv")?;
    writeln!(f, "vertex,x,y,z,gap,arc,last,side,source,u,v,time")?;
    for (i, (j, uses)) in net.vertices.iter().enumerate() {
        let [x, y, z] = j.point;
        for (u, h) in uses.iter().zip(&j.sectors) {
            let [a, b, t] = h.args;
            writeln!(
                f,
                "{i},{x},{y},{z},{},{},{},{},{:?},{a},{b},{t}",
                j.gap, u.arc, u.last, u.side, h.generator
            )?;
        }
    }
    f.flush()?;
    let mut f = create("wires.csv")?;
    writeln!(f, "wire,source,closed,arc,side,reversed")?;
    for (i, w) in net.wires.iter().enumerate() {
        for u in &w.uses {
            writeln!(
                f,
                "{i},{:?},{},{},{},{}",
                w.generator, w.closed, u.arc, u.side, u.last
            )?;
        }
    }
    f.flush()
}

// Geometry for the independent STEP audit. Keep endpoint planes,
// quadrics and control nets in their original parameterization.
// For swept edges supply the source once and the common rigid motion
// separately. These poses are for STEP conversion only.
fn supports(dir: &str, b: &cad_kernel::topo::Brep, path: &Trajectory) -> std::io::Result<()> {
    use cad_kernel::{
        geom::{Curve, Surface},
        topo::EdgeCurve,
    };
    std::fs::create_dir_all(dir)?;
    let mut f = std::io::BufWriter::new(std::fs::File::create(
        std::path::Path::new(dir).join("supports.jsonl"),
    )?);
    for k in 0..=64 {
        let t = k as f64 / 64.;
        let m = path
            .at(t)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let axes = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|v| m.vector(v));
        let twist = cad_kernel::trajectory::Twist::body(m);
        writeln!(
            f,
            r#"["motion",{t},{:?},{axes:?},{:?},{:?}]"#,
            m.point([0.; 3]),
            twist.v0,
            twist.omega
        )?;
    }
    for (i, h) in b.faces().iter().enumerate() {
        let loops: Vec<Vec<usize>> = h
            .loops
            .iter()
            .map(|lp| lp.iter().map(|c| c.edge.index()).collect())
            .collect();
        writeln!(f, r#"["loops",{i},{loops:?}]"#)?;
        let s = &h.surface;
        let frame = s.frame();
        let axes = [frame.o, frame.z, frame.x];
        match s {
            Surface::BSpline(_, net) => writeln!(
                f,
                r#"["face",{i},"spline",{},{},{:?},{:?},{:?},{:?}]"#,
                net.du,
                net.dv,
                net.uknots,
                net.vknots,
                net.poles,
                net.weights.as_deref().unwrap_or_default()
            )?,
            Surface::Extrusion(_, c) => {
                if let Curve::BSpline(s) = c.as_ref() {
                    writeln!(
                        f,
                        r#"["face",{i},"extrusion",{:?},{},{:?},{:?},{:?}]"#,
                        frame.z,
                        s.degree,
                        s.knots,
                        s.poles,
                        s.weights.as_deref().unwrap_or_default()
                    )?;
                }
            }
            Surface::Plane(_) => writeln!(f, r#"["face",{i},"plane",{axes:?}]"#)?,
            Surface::Sphere(_, r) | Surface::Cylinder(_, r) => {
                writeln!(f, r#"["face",{i},"{}",{axes:?},{r}]"#, s.kind())?
            }
            Surface::Cone(_, r, a) | Surface::Torus(_, r, a) => {
                writeln!(f, r#"["face",{i},"{}",{axes:?},{r},{a}]"#, s.kind())?
            }
            _ => {}
        }
    }
    for (i, e) in b.edges().iter().enumerate() {
        let EdgeCurve::Curve(c) = &e.curve else {
            continue;
        };
        match c {
            Curve::Line { .. } => writeln!(
                f,
                r#"["edge",{i},"line",{:?},{:?}]"#,
                e.t,
                e.t.map(|u| c.point(u))
            )?,
            Curve::Circle(p, r) => writeln!(
                f,
                r#"["edge",{i},"circle",{:?},{:?},{r}]"#,
                e.t,
                [p.o, p.x, p.y]
            )?,
            Curve::Ellipse(p, a, b) => writeln!(
                f,
                r#"["edge",{i},"ellipse",{:?},{:?},{a},{b}]"#,
                e.t,
                [p.o, p.x, p.y]
            )?,
            Curve::BSpline(s) => writeln!(
                f,
                r#"["edge",{i},"spline",{},{:?},{:?},{:?}]"#,
                s.degree,
                s.knots,
                s.poles,
                s.weights.as_deref().unwrap_or_default()
            )?,
            Curve::Traced(_) => {
                if let Some((knots, poles)) = spline_for_step(c, e.t) {
                    writeln!(f, r#"["edge",{i},"spline",3,{knots:?},{poles:?},[]]"#)?;
                }
            }
            _ => {}
        }
    }
    f.flush()
}

// Only the exchange representation needs splines for the intersections
// carried by the source. Check the cubic against the original curve
// between interpolation nodes. This is a sampled error check.
fn spline_for_step(
    c: &cad_kernel::geom::Curve,
    [a, b]: [f64; 2],
) -> Option<(Vec<f64>, Vec<[f64; 3]>)> {
    let mut knots = vec![a; 4];
    let mut poles = vec![c.point(a)];
    let mut stack = vec![(a, b, 0)];
    while let Some((l, r, depth)) = stack.pop() {
        let (p, dp) = c.d1(l);
        let (q, dq) = c.d1(r);
        let h = (r - l) / 3.;
        let u = add(p, scale(dp, h));
        let v = sub(q, scale(dq, h));
        let fits = (1..8).all(|i| {
            let x = i as f64 / 8.;
            let y = 1. - x;
            let loc = add(
                add(scale(p, y * y * y), scale(q, x * x * x)),
                add(scale(u, 3. * x * y * y), scale(v, 3. * x * x * y)),
            );
            norm(sub(loc, c.point(l + (r - l) * x))) < 3e-8
        });
        if fits {
            poles.extend([u, v, q]);
            knots.extend([r; 3]);
            if poles.len() > 1537 {
                return None;
            }
        } else {
            if depth >= 22 {
                return None;
            }
            let m = 0.5 * (l + r);
            stack.extend([(m, r, depth + 1), (l, m, depth + 1)]);
        }
    }
    knots.push(b);
    Some((knots, poles))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmark_motion_units_and_errors() {
        assert_eq!(
            parse_motion("360,180,90,0").unwrap(),
            ([TAU, PI, FRAC_PI_2], 0.)
        );
        assert_eq!(
            parse_motion("0, -90,0,1").unwrap(),
            ([0., -FRAC_PI_2, 0.], 1.)
        );
        for bad in ["", "1,2,3", "1,2,3,4,5", "0,NaN,90,0", "0,1,2,inf"] {
            assert!(parse_motion(bad).is_err());
        }
    }
}

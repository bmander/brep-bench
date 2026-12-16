//! cargo run --release --example analytical_benchy -- [search_intervals] [view.ppm]
//! Use "sections" instead of the view filename for interactive queries.
//! Read x y z dx dy dz, one line per query, on standard input.
//! Analytical sweep probe. Uses the integration boat without modifying
//! its construction. The optional view is ray cast from the charts.
#[path = "../src/cases/integration/benchy.rs"]
mod benchy;
#[allow(dead_code)]
#[path = "../src/sketch.rs"]
mod sketch;
use cad_kernel::{
    geom::tolerance,
    swept::degree::{self, Envelope, Hit, Seam},
    trajectory::Trajectory,
    util::{self, space::*},
};
use degree::Generator::{Edge, End, Face, Start};
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::*,
    io::Write,
    time::Instant,
};

fn main() -> Result<(), String> {
    let now = Instant::now();
    let b = benchy::build()?;
    eprintln!(
        "boat {:?} {} faces {} edges. Source check {:?}",
        now.elapsed(),
        b.faces().len(),
        b.edges().len(),
        b.check(tolerance(b.size()))
    );
    let path = Trajectory::bezier_tumble(
        [0., 0., 15.],
        [
            [0., 0., 15.],
            [80., 0., 15.],
            [120., 80., 75.],
            [200., 80., 75.],
        ],
        [TAU, PI, FRAC_PI_2],
    )?;
    let n = std::env::args().nth(1).map_or(192, |x| x.parse().unwrap());
    let start = Instant::now();
    let env = Envelope::new(&b, &path, [0., 1.], n)?;
    eprintln!(
        "Indexed in {:?}, total {:?}",
        start.elapsed(),
        now.elapsed()
    );
    if std::env::args().nth(2).as_deref() == Some("sections") {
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
    let mut found = BTreeSet::new();
    let mut seeds = Vec::new();
    for axis in 0..3 {
        let start = Instant::now();
        let mut dir = [0.; 3];
        dir[axis] = 1.;
        let nx = [256, 160, 132];
        let lo = [-35., -40., -10.];
        let (j, k) = ((axis + 1) % 3, (axis + 2) % 3);
        let rows = util::par::indices(nx[j] * nx[k], |i| {
            let mut o = lo;
            o[j] += (i % nx[j]) as f64 + 0.413;
            o[k] += (i / nx[j]) as f64 + 0.637;
            env.section(o, dir)
                .map_err(|e| format!("{o:?} {dir:?} {e}"))
        })
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
        let mut volume = 0.;
        let mut count = 0;
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.len() % 2, 0);
            for pair in row.chunks_exact(2) {
                assert!(pair[0].normal[axis] < 0. && pair[1].normal[axis] > 0.);
                volume += pair[1].distance - pair[0].distance;
            }
            count += row.len();
            for &a in row {
                found.insert(a.generator);
                for offset in [1, nx[j]] {
                    if i < offset || (offset == 1 && i % nx[j] == 0) {
                        continue;
                    }
                    for &b in &rows[i - offset] {
                        let join = matches!(
                            (a.generator, b.generator),
                            (Face(_), Edge(_)) | (Edge(_), Face(_))
                        );
                        if (!join && dot(a.normal, b.normal) > 0.998 && a.generator == b.generator)
                            || (a.generator == b.generator && (a.args[2] - b.args[2]).abs() < 0.002)
                            || a.normal[axis] * b.normal[axis] < 0.
                            || (a.distance - b.distance).abs() > 2.
                        {
                            continue;
                        }
                        seeds.push([a, b]);
                    }
                }
            }
        }
        eprintln!(
            "axis {axis} {} sections {count} exposed hits volume {volume} in {:?}",
            rows.len(),
            start.elapsed()
        );
    }
    eprintln!(
        "{} visible generators, {} starting pairs",
        found.len(),
        seeds.len()
    );
    trace(&env, &seeds)?;
    eprintln!("Elapsed including boat and diagnostics {:?}", now.elapsed());
    if let Some(file) = std::env::args().nth(2) {
        render(&env, &file)?;
    }
    Ok(())
}

// Follow regular arcs independently for each pair of generators.
// The end of a trace is a limit of continuation, not a model vertex.
fn follow(env: &Envelope, seeds: &[[Hit; 2]], mut near: Vec<Seam>) -> (Vec<Vec<Seam>>, usize) {
    let mut paths = Vec::new();
    let mut failed = 0;
    for &[a, b] in seeds {
        let p = scale(add(a.point, b.point), 0.5);
        if near.iter().any(|s| norm(sub(s.point, p)) < 0.65) {
            continue;
        }
        let candidate = match (a.generator, b.generator) {
            (Start(i) | End(i), Face(j)) if i == j => env.cap_contact(a, p),
            (Face(i), Start(j) | End(j)) if i == j => env.cap_contact(b, p),
            (Edge(_), Face(_)) => env.join(a, b, p),
            (Face(_), Edge(_)) => env.join(b, a, p),
            _ if (a.args[2] - b.args[2]).abs() < 0.05 => env.boundary([a, b], p),
            _ => Ok(None),
        };
        let candidate = match candidate {
            Ok(None) if dot(a.normal, b.normal) < 0.998 => env.intersect([a, b], p),
            other => other,
        };
        let seed = match candidate {
            Ok(Some(s)) if norm(sub(p, s.point)) < 2. => s,
            Err(_) => {
                failed += 1;
                continue;
            }
            _ => continue,
        };
        if near.iter().any(|s| norm(sub(s.point, seed.point)) < 0.15) {
            continue;
        }
        let mut points = vec![seed];
        for sign in [-1., 1.] {
            let mut s = seed;
            let mut ds = 0.25;
            for _ in 0..1200 {
                match env.advance(s, sign * ds) {
                    Ok(Some(q)) => {
                        if norm(sub(q.point, seed.point)) < ds * 0.5
                            || near
                                .iter()
                                .any(|old| norm(sub(old.point, q.point)) < ds * 0.5)
                        {
                            break;
                        }
                        s = q;
                        points.push(q);
                        ds = (ds * 1.4).min(0.35);
                    }
                    Ok(None) | Err(_) if ds > 0.001 => {
                        ds *= 0.5;
                    }
                    Err(_) => {
                        failed += 1;
                        break;
                    }
                    _ => break,
                }
            }
            if sign < 0. {
                points.reverse()
            }
        }

        near.extend_from_slice(&points);
        paths.push(points);
    }
    (paths, failed)
}

fn trace(env: &Envelope, seeds: &[[Hit; 2]]) -> Result<(), String> {
    let mut groups = BTreeMap::new();
    for &[a, b] in seeds {
        let mut key = [a.generator, b.generator];
        key.sort();
        groups.entry(key).or_insert_with(Vec::new).push([a, b]);
    }
    let mut known = BTreeMap::<_, Vec<Seam>>::new();
    let mut traces = Vec::new();
    let mut junction_errors = 0;
    for pass in 0..6 {
        let items = std::mem::take(&mut groups).into_iter().collect::<Vec<_>>();
        let batch = util::par::indices(items.len(), |i| {
            let (key, seeds) = &items[i];
            follow(env, seeds, known.get(key).cloned().unwrap_or_default())
        });
        let mut endpoints = Vec::new();
        for ((key, _), (paths, _)) in items.iter().zip(&batch) {
            for path in paths {
                known.entry(*key).or_default().extend_from_slice(path);
                if path.len() > 1 {
                    endpoints.push(path[0]);
                    endpoints.push(*path.last().unwrap());
                }
            }
        }
        traces.extend(batch);
        eprintln!("pass {pass} {} endpoints", endpoints.len());
        if pass == 5 || endpoints.is_empty() {
            break;
        }
        // Around a trace end, sample a small transverse circle to
        // discover the generators across the junction. The samples
        // are starts only. Continuation solves both generators again.
        let starts = util::par::indices(endpoints.len(), |i| {
            let s = endpoints[i];
            let d = unit(add(s.sides[0].normal, s.sides[1].normal));
            let mut ring = Vec::<Hit>::new();
            let mut errors = 0;
            for k in 0..10 {
                let a = (k as f64 + 0.23) * TAU / 10.;
                let p = add(
                    s.point,
                    add(
                        scale(s.tangent, 0.04 * a.cos()),
                        scale(cross(d, s.tangent), 0.04 * a.sin()),
                    ),
                );
                let result = env
                    .section(p, d)
                    .or_else(|_| env.section(p, unit(add(d, scale(s.tangent, 0.17)))));
                if let Ok(hits) = result {
                    for h in hits {
                        if h.distance.abs() < 0.17
                            && dot(d, h.normal) > 0.
                            && !ring.iter().any(|q| {
                                q.generator == h.generator && (q.args[2] - h.args[2]).abs() < 0.002
                            })
                        {
                            ring.push(h)
                        }
                    }
                } else {
                    errors += 1;
                }
            }
            (ring, errors)
        });
        for (ring, errors) in starts {
            junction_errors += errors;
            for (i, &a) in ring.iter().enumerate() {
                for &b in &ring[..i] {
                    let mut key = [a.generator, b.generator];
                    key.sort();
                    groups.entry(key).or_insert_with(Vec::new).push([a, b]);
                }
            }
        }
    }
    let mut arcs = 0;
    let mut count = 0;
    let mut gap: f64 = 0.;
    let mut failed = 0;
    let mut file = std::io::BufWriter::new(std::io::stdout());
    writeln!(file, "arc,kind,x,y,z,source1,t1,source2,t2,gap").unwrap();
    for (paths, errors) in traces {
        failed += errors;
        for points in paths {
            for &s in &points {
                let [a, b] = s.sides;
                let [x, y, z] = s.point;
                let d = norm(sub(a.point, b.point));
                gap = gap.max(d);
                writeln!(
                    file,
                    "{arcs},{:?},{x},{y},{z},\"{:?}\",{},\"{:?}\",{},{d}",
                    s.kind, a.generator, a.args[2], b.generator, b.args[2]
                )
                .unwrap();
            }
            count += points.len();
            arcs += 1;
        }
    }
    eprintln!("{arcs} traces, {count} points, largest gap {gap} mm, {failed} trace errors and {junction_errors} junction probe errors");
    Ok(())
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

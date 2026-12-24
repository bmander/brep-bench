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
    swept::degree::{self, Envelope, Hit, Seam},
    trajectory::Trajectory,
    util::{self, clock::timed, space::*},
    V,
};
use degree::Generator::{Edge, End, Face, Start};
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::*,
    io::Write,
    time::Instant,
};

fn main() -> Result<(), String> {
    // SOLVENT_BREP_TIME prints the wall and processor times of each phase.
    let _ = cad_kernel::Context::from_vars(|k| std::env::var_os(k)).set_default();
    let now = Instant::now();
    let primary_only = std::env::var_os("BENCHY_PRIMARY_ONLY").is_some();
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
        Some("align-insets") => align_insets(b, allowance)?,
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
    let start = Instant::now();
    let env = timed("index", || Envelope::new(&b, &path, [0., 1.], n))?
        .with_source_uncertainty(allowance)?;
    eprintln!("Source uncertainty allowance {allowance:e} mm");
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
    let initial = discover(&env, PRIMARY, None)?;
    eprintln!(
        "{} unresolved trim ends before continuation",
        score(&initial.1).0
    );
    let mut best = finish_tracing(&env, initial)?;
    report_closure("Primary", &best, now);
    if !primary_only {
        if let Some(region) = Region::around_open_ends(&best) {
            let local = discover(&env, RETRIES[0], Some(&region))
                .and_then(|trial| exchange(&env, &best, trial));
            match local {
                Ok(Some(closed)) if score(&closed.1) == (0, 0) => {
                    best = closed;
                    report_closure("Local retry", &best, now);
                }
                _ => eprintln!("Local search incomplete, retrying full grid"),
            }
        }
    }
    for config in RETRIES {
        if primary_only || score(&best.1) == (0, 0) {
            break;
        }
        let retry = || -> Result<_, String> {
            let index;
            let search = if config.bins == PRIMARY.bins {
                &env
            } else {
                index = Envelope::new(&b, &path, [0., 1.], n * config.bins / PRIMARY.bins)?
                    .with_source_uncertainty(allowance)?;
                &index
            };
            exchange(&env, &best, discover(search, config, None)?)
        };
        match retry() {
            Ok(Some(next)) => {
                best = next;
                report_closure("Improved", &best, now);
            }
            Ok(None) => eprintln!("No improvement in final closure"),
            Err(error) => eprintln!("Independent tracing failed, retaining prior trims. {error}"),
        }
        eprintln!(
            "Selected after retry (ends, open wires) {:?}",
            score(&best.1)
        );
    }
    let (paths, net) = canonicalize(best)?;
    if let Some(dir) = std::env::args().nth(3).filter(|s| s != "-") {
        export_topology(&net, &dir).map_err(|e| e.to_string())?;
    }
    if primary_only {
        eprintln!(
            "Primary trim network in {:?}, {} open ends",
            now.elapsed(),
            score(&net).0
        );
        if score(&net).0 != 0 || net.wires.iter().any(|wire| !wire.closed) {
            return Err("primary trim network is open".into());
        }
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
    if let Some(file) = std::env::args().nth(2).filter(|s| s != "-") {
        render(&env, &file)?;
    }
    Ok(())
}

// The cap coordinates are shared even if the returning face has a
// different inverse time. Keep separate periodic lifts and real visits.
fn same_lift(a: Hit, b: Hit) -> bool {
    a.generator == b.generator
        && a.args
            .into_iter()
            .zip(b.args)
            .all(|(x, y)| (x - y).abs() <= 4096. * f64::EPSILON * x.abs().max(y.abs()).max(1.))
        && dot(a.normal, b.normal) > 1. - 1e-12
}

// A two-station tangent can collapse when both ends are clipped to
// the same vertex. Remove only a singleton edge wire with identical
// edge parameters and no interior samples. Its incident face must
// continue through that vertex in the very same material chart.
fn canonicalize((mut paths, mut net): Tracing) -> Result<Tracing, String> {
    let mut remove = BTreeSet::new();
    for wire in &net.wires {
        let [u] = wire.uses.as_slice() else { continue };
        if !wire.closed || !matches!(wire.generator, Edge(_)) {
            continue;
        }
        let i = u.arc;
        let [a, b] = paths[i].as_slice() else {
            continue;
        };
        let [Some(j), Some(k)] = net.ends[i] else {
            continue;
        };
        let (v, fan) = &mut net.vertices[j];
        let edge = u.side;
        let face = 1 - edge;
        if j != k
            || a.kind != degree::SeamKind::Tangent
            || b.kind != a.kind
            || a.point != v.point
            || b.point != v.point
            || a.sides[edge].args != b.sides[edge].args
            || !matches!(a.sides[face].generator, Face(_))
            || !same_lift(a.sides[face], b.sides[face])
            || fan.len() != 4
        {
            continue;
        }
        let Some(m) = fan.iter().position(|z| z.arc == i && z.side == face) else {
            continue;
        };
        if fan[(m + 1) % 4].arc != i
            || !same_lift(v.sectors[m], v.sectors[(m + 2) % 4])
            || fan[(m + 2) % 4].arc == fan[(m + 3) % 4].arc
        {
            continue;
        }
        fan.rotate_left(m);
        v.sectors.rotate_left(m);
        fan.drain(..2);
        v.sectors.drain(..2);
        remove.insert(i);
    }
    if !remove.is_empty() {
        let mut map = vec![0; paths.len()];
        for &i in remove.iter().rev() {
            paths.remove(i);
            net.ends.remove(i);
        }
        for (next, old) in (0..map.len()).filter(|i| !remove.contains(i)).enumerate() {
            map[old] = next;
        }
        for (_, fan) in &mut net.vertices {
            for u in fan {
                u.arc = map[u.arc];
            }
        }
        for w in &mut net.wires {
            w.uses.retain(|u| !remove.contains(&u.arc));
            for u in &mut w.uses {
                u.arc = map[u.arc];
            }
        }
        net.wires.retain(|w| !w.uses.is_empty());
        paths = net.clipped(&paths)?;
        eprintln!("Contracted {} collapsed tangent loops", remove.len());
    }
    for (v, fan) in &net.vertices {
        for (k, u) in fan.iter().enumerate() {
            let p = &mut paths[u.arc];
            let tip = if u.last { p.last_mut() } else { p.first_mut() }.unwrap();
            for j in 0..2 {
                let sector = v.sectors[(k + j) % fan.len()];
                let h = &mut tip.sides[u.side ^ j];
                if matches!(sector.generator, Start(_) | End(_))
                    && h.args[2] == sector.args[2]
                    && same_lift(*h, sector)
                {
                    *h = sector;
                }
            }
        }
    }
    Ok((paths, net))
}

fn report_closure(label: &str, (paths, net): &Tracing, start: Instant) {
    let (ends, wires) = score(net);
    eprintln!(
        "{label} after branch ordering in {:?}, {ends} open ends, {wires} open wires",
        start.elapsed()
    );
    if ends != 0 {
        let mut pairs = BTreeMap::new();
        for (path, tips) in paths.iter().zip(&net.ends) {
            let mut pair = path[0].sides.map(|h| h.generator);
            pair.sort();
            for _ in tips.iter().filter(|end| end.is_none()) {
                *pairs.entry(pair).or_insert(0usize) += 1;
            }
        }
        eprintln!("Open ends by generator pair {pairs:?}");
    }
}

// Compare only clipped, branch-ordered networks. A grid can appear to
// resolve many ends which local continuation would have closed anyway.
// See cad-kernel/lean/TrimRetry.lean.
fn score(net: &degree::Network) -> (usize, usize) {
    (
        net.ends
            .iter()
            .flatten()
            .filter(|end| end.is_none())
            .count(),
        net.wires.iter().filter(|wire| !wire.closed).count(),
    )
}

fn improves(best: &degree::Network, candidate: &degree::Network) -> bool {
    score(candidate) < score(best)
}

fn finish_tracing(env: &Envelope, (mut paths, mut net): Tracing) -> Result<Tracing, String> {
    if score(&net).0 != 0 {
        net = timed("complete", || env.complete(&mut paths, net, PRIMARY.reach))?;
        if score(&net).0 != 0 {
            net = timed("close_intervals", || {
                env.close_intervals(&mut paths, net, PRIMARY.reach)
            })?;
        }
    }
    // A closed permutation may still take the wrong branch at a diagonal return.
    net = timed("resolve_branch_order", || {
        env.resolve_branch_order(&mut paths, net)
    })?;
    Ok((net.clipped(&paths)?, net))
}

fn exchange(env: &Envelope, best: &Tracing, other: Tracing) -> Result<Option<Tracing>, String> {
    let (alt, net) = finish_tracing(env, other)?;
    // Keep whole components between matching stars. A sparse grid can
    // miss an entire component, so never replace the whole tracing just
    // because it has fewer loose ends.
    let (mut paths, current) = best.clone();
    let merged = timed("reconcile", || env.reconcile(&mut paths, current, &alt, &net))?;
    if !improves(&best.1, &merged) {
        return Ok(None);
    }
    // Both sides have already been ordered. Check the new interfaces,
    // including any newly enabled return, before committing the exchange.
    let merged = env.resolve_branch_order(&mut paths, merged)?;
    if !improves(&best.1, &merged) {
        return Ok(None);
    }
    Ok(Some((merged.clipped(&paths)?, merged)))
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

// Change the discovery rays and the predictor steps, keeping the
// trajectory, source uncertainty and geometric acceptance tests fixed.
#[derive(Copy, Clone)]
struct Sampling {
    bins: usize, // relative to the primary index, in sixths
    phase: [f64; 2],
    walk: [f64; 3], // initial, maximum, minimum step (mm)
    branch: [f64; 3],
    reach: f64,
}
const PRIMARY: Sampling = Sampling {
    bins: 6,
    phase: [0.413, 0.637],
    walk: [0.25, 0.35, 0.001],
    branch: [0.01, 0.26, 0.0004],
    reach: 0.01,
};
const RETRIES: [Sampling; 5] = [
    Sampling {
        bins: 6,
        phase: [0.263, 0.334],
        walk: [0.13, 0.18, 0.0012],
        branch: [0.012, 0.35, 0.0003],
        reach: 0.008,
    },
    Sampling {
        bins: 6,
        phase: [0.819, 0.131],
        walk: [0.21, 0.25, 0.00016],
        branch: [0.006, 0.18, 0.00012],
        reach: 0.018,
    },
    Sampling {
        bins: 9,
        phase: [0.771, 0.823],
        walk: [0.27, 0.42, 0.00032],
        branch: [0.009, 0.28, 0.00032],
        reach: 0.012,
    },
    Sampling {
        bins: 8,
        phase: [0.313, 0.951],
        walk: [0.35, 0.45, 0.001],
        branch: [0.009, 0.26, 0.0004],
        reach: 0.01,
    },
    Sampling {
        bins: 6,
        phase: [0.572, 0.232],
        walk: [0.18, 0.30, 0.001],
        branch: [0.017, 0.16, 0.0006],
        reach: 0.005,
    },
];
type Tracing = (Vec<Vec<Seam>>, degree::Network);

// Restrict *starts* only. Continue each proposed arc to its natural
// endpoints. The sparse trial is never used as a replacement network:
// exchange requires whole components bounded by compatible stars.
struct Region {
    pairs: BTreeSet<[degree::Generator; 2]>,
    centers: Vec<V>,
}

impl Region {
    fn around_open_ends((paths, net): &Tracing) -> Option<Self> {
        let count = score(net).0;
        if !(1..=32).contains(&count) {
            return None;
        }
        let mut centers = vec![];
        let mut arcs = BTreeSet::new();
        for (i, ends) in net.ends.iter().enumerate() {
            for (k, end) in ends.iter().enumerate() {
                if end.is_none() {
                    arcs.insert(i);
                    centers.push(if k == 0 {
                        paths[i][0].point
                    } else {
                        paths[i].last()?.point
                    });
                }
            }
        }
        // One hop reaches the other arms of the first anchor, the
        // next supplies context for the continuation at those arms.
        // A fixed spatial crop can miss the far end of a long arc.
        for _ in 0..2 {
            let mut next = arcs.clone();
            for i in arcs {
                for &v in net.ends[i].iter().flatten() {
                    for u in &net.vertices[v].1 {
                        next.insert(u.arc);
                    }
                }
            }
            arcs = next;
        }
        let pairs = arcs.iter().map(|&i| Self::key(paths[i][0].sides)).collect();
        Some(Self { pairs, centers })
    }
    fn key(sides: [Hit; 2]) -> [degree::Generator; 2] {
        let mut a = sides.map(|q| q.generator);
        a.sort();
        a
    }
    // One grid pitch around a tip also admits a missing generator
    // pair that does not yet exist in the primary network.
    fn contains(&self, p: V, sides: [Hit; 2]) -> bool {
        self.pairs.contains(&Self::key(sides)) || self.centers.iter().any(|&q| norm(sub(p, q)) < 1.)
    }
}

fn discover(env: &Envelope, cfg: Sampling, region: Option<&Region>) -> Result<Tracing, String> {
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
            o[j] += (i % nx[j]) as f64 + cfg.phase[0];
            o[k] += (i / nx[j]) as f64 + cfg.phase[1];
            env.section(o, dir)
                .or_else(|_| {
                    o[j] += 0.001;
                    env.section(o, dir)
                })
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
                        if region
                            .is_none_or(|r| r.contains(scale(add(a.point, b.point), 0.5), [a, b]))
                        {
                            seeds.push([a, b]);
                        }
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
    timed("trace", || trace(env, &seeds, cfg, region))
}

// Follow regular arcs independently for each pair of generators.
// The end of a trace is a limit of continuation, not a model vertex.
// A shared label pair can support unrelated intersection curves,
// including both a tangency and a later transverse return.
fn same_visit(a: &Seam, b: &Seam) -> bool {
    a.kind == b.kind
        && dot(a.tangent, b.tangent).abs() > 0.95
        && [0, 1].into_iter().any(|swap| {
            (0..2).all(|k| {
                let (l, r) = (a.sides[k], b.sides[k ^ swap]);
                l.generator == r.generator
                    && (l.args[2] - r.args[2]).abs() < 0.004
                    && dot(l.normal, r.normal) > 0.94
            })
        })
}

fn follow(
    env: &Envelope,
    seeds: &[[Hit; 2]],
    mut near: Vec<Seam>,
    cfg: Sampling,
) -> (Vec<Vec<Seam>>, usize) {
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
            (Face(i), Face(j)) if i != j && (a.args[2] - b.args[2]).abs() < 0.04 => {
                env.smooth([a, b], p)
            }
            (Edge(_), Face(_)) => env.join(a, b, p),
            (Face(_), Edge(_)) => env.join(b, a, p),
            _ if (a.args[2] - b.args[2]).abs() < 0.05 => env.boundary([a, b], p),
            _ => Ok(None),
        };
        let candidate = match candidate {
            Ok(None) if dot(a.normal, b.normal) < 0.999999995 => env.intersect([a, b], p),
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
        if near
            .iter()
            .any(|s| norm(sub(s.point, seed.point)) < 0.15 && same_visit(s, &seed))
        {
            continue;
        }
        let mut points = vec![seed];
        for sign in [-1., 1.] {
            let mut s = seed;
            let mut ds = cfg.walk[0];
            for _ in 0..1200 {
                match env.advance(s, sign * ds) {
                    Ok(Some(q)) => {
                        if norm(sub(q.point, seed.point)) < ds * 0.5
                            || near.iter().any(|old| {
                                norm(sub(old.point, q.point)) < ds * 0.5 && same_visit(old, &q)
                            })
                        {
                            break;
                        }
                        s = q;
                        points.push(q);
                        ds = (ds * 1.4).min(cfg.walk[1]);
                    }
                    Ok(None) | Err(_) if ds > cfg.walk[2] => {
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

fn trace(
    env: &Envelope,
    seeds: &[[Hit; 2]],
    cfg: Sampling,
    region: Option<&Region>,
) -> Result<Tracing, String> {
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
        // Take the pairs with most starts first, so that none of them is
        // left to run alone at the end.
        let mut order = (0..items.len()).collect::<Vec<_>>();
        order.sort_by_key(|&i| std::cmp::Reverse(items[i].1.len()));
        let mut batch = util::par::map(&order, |&i| {
            let (key, seeds) = &items[i];
            let near = known.get(key).cloned().unwrap_or_default();
            (i, follow(env, seeds, near, cfg))
        });
        batch.sort_by_key(|&(i, _)| i);
        let batch = batch.into_iter().map(|(_, b)| b).collect::<Vec<_>>();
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
        if let Some(r) = region {
            endpoints.retain(|s| r.contains(s.point, s.sides));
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
                    if region.is_none_or(|r| r.contains(scale(add(a.point, b.point), 0.5), [a, b]))
                    {
                        groups.entry(key).or_insert_with(Vec::new).push([a, b]);
                    }
                }
            }
        }
    }
    let mut failed = traces.iter().map(|(_, n)| n).sum::<usize>();
    let mut paths: Vec<_> = traces
        .into_iter()
        .flat_map(|(paths, _)| paths)
        .filter(|p| p.len() > 1)
        .collect();
    for p in &mut paths {
        if let Some(n) = env.circuit_end(p) {
            p.truncate(n);
            p.push(p[0]);
        }
    }
    let net = timed("recover", || recover(env, &mut paths, &mut failed, cfg, region))?;
    let net = timed("split_circuits", || env.split_circuits(&mut paths, net))?;
    let net = timed("bridge_short_trims", || {
        env.bridge_short_trims(&mut paths, net, cfg.reach)
    })?;
    let net = timed("split_contacts", || env.split_contacts(&mut paths, net))?;
    let net = timed("complete_circles", || env.complete_circles(&mut paths, net))?;
    eprintln!("{failed} trace errors and {junction_errors} junction probe errors");
    Ok((net.clipped(&paths)?, net))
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

// Two branches can share their generators and a terminal point,
// for example when an edge meets itself at two different times.
// At a common endpoint compare directed departures as well.
fn repeats(p: &[Seam], v: &[Seam]) -> bool {
    if p[0].kind != v[0].kind {
        return false;
    }
    for i in [0, p.len() - 1] {
        for j in [0, v.len() - 1] {
            let a = p[i];
            let b = v[j];
            let turn = if (i == 0) == (j == 0) { 1. } else { -1. };
            if norm(sub(a.point, b.point)) >= 0.001 || turn * dot(a.tangent, b.tangent) < 0.8 {
                continue;
            }
            if [0, 1].into_iter().any(|swap| {
                (0..2).all(|k| {
                    let l = a.sides[k];
                    let r = b.sides[k ^ swap];
                    l.generator == r.generator && (l.args[2] - r.args[2]).abs() < 0.0005
                })
            }) {
                return true;
            }
        }
    }
    false
}

// The reverse continuation may reach a missing corner that the first
// pass missed. A common start alone doesn't tell which trace to keep.
// Recompute the incidence graph and require a strict gain, preserving
// all earlier assignments on every other arc.
fn resolve_alternatives(
    env: &Envelope,
    paths: &mut [Vec<Seam>],
    mut net: degree::Network,
    alternatives: Vec<(usize, Vec<Seam>)>,
    r: f64,
) -> degree::Network {
    let mut changed = 0;
    for (i, mut candidate) in alternatives {
        let ends = net.ends[i];
        if ends.iter().all(Option::is_some) {
            continue;
        }
        let tip = |p: &[Seam], k: usize| p[if k == 0 { 0 } else { p.len() - 1 }].point;
        if !(0..2).any(|j| {
            // The new endpoint needs an unassigned neighbour.
            let x = tip(&candidate, j);
            (0..2).all(|k| norm(sub(x, tip(&paths[i], k))) > 0.001)
                && paths.iter().enumerate().any(|(l, q)| {
                    l != i
                        && (0..2).any(|k| net.ends[l][k].is_none() && norm(sub(x, tip(q, k))) < r)
                })
        }) {
            continue;
        }
        std::mem::swap(&mut paths[i], &mut candidate);
        if let Ok(next) = env.sew_with_returns(paths, r, 8. * r) {
            let gain = next.ends[i].iter().flatten().count() > ends.iter().flatten().count();
            if gain
                && net
                    .ends
                    .iter()
                    .zip(&next.ends)
                    .enumerate()
                    .all(|(j, (a, b))| i == j || (0..2).all(|k| a[k].is_none() || b[k].is_some()))
            {
                net = next;
                changed += 1;
                continue;
            }
        }
        std::mem::swap(&mut paths[i], &mut candidate);
    }
    eprintln!(
        "retained {changed} alternate continuations, {} closed, {} open",
        net.wires.iter().filter(|w| w.closed).count(),
        net.wires.iter().filter(|w| !w.closed).count()
    );
    net
}

// Recover branches missed by the longer initial steps. Predictions
// only seed continuation. Every station is solved and clipped again.
fn recover(
    env: &Envelope,
    paths: &mut Vec<Vec<Seam>>,
    failed: &mut usize,
    cfg: Sampling,
    region: Option<&Region>,
) -> Result<degree::Network, String> {
    let now = Instant::now();
    let key = |s: &Seam| {
        let mut k = s.sides.map(|h| h.generator);
        k.sort();
        k
    };
    let r = cfg.reach;
    let mut pass = 0;
    let mut cache = BTreeMap::new();
    let mut attempted = BTreeSet::new();
    let mut alternatives = Vec::new();
    loop {
        let net = timed("sew", || env.sew_with_returns(paths, r, 8. * r))?;
        let closed = net.wires.iter().filter(|w| w.closed).collect::<Vec<_>>();
        eprintln!(
            "r={r} {:?} vertices {}, solved {} of {} ends, {} closed loops ({} uses), {} open",
            now.elapsed(),
            net.vertices.len(),
            net.ends.iter().flatten().filter(|v| v.is_some()).count(),
            net.ends.len() * 2,
            closed.len(),
            closed.iter().map(|w| w.uses.len()).sum::<usize>(),
            net.wires.len() - closed.len()
        );
        if pass == 5 || net.wires.len() == closed.len() {
            return Ok(resolve_alternatives(env, paths, net, alternatives, r));
        }
        let mut starts = timed("departures", || env.departures(paths, &net, r));
        if pass == 0 {
            starts.extend(env.cap_seeds(paths));
        }
        // Cap rims can expose a new neighboring chart on the final
        // recovery passes. Only new ends pay for a visibility search.
        {
            let tips = paths
                .iter()
                .enumerate()
                .flat_map(|(i, p)| {
                    [p[0], *p.last().unwrap()]
                        .into_iter()
                        .enumerate()
                        .filter(|(k, s)| {
                            net.ends[i][*k].is_none()
                                && region.is_none_or(|r| r.contains(s.point, s.sides))
                        })
                        .map(|(k, s)| ((i, k), s))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            // Proposals depend only on a fixed arc end. Retest them
            // against the changing network without repeating the search.
            let fresh = tips
                .iter()
                .filter(|(id, _)| !cache.contains_key(id))
                .collect::<Vec<_>>();
            let proposals = timed("reveal", || {
                util::par::indices(fresh.len(), |i| env.reveal(fresh[i].1, r))
            });
            for ((id, _), v) in fresh.into_iter().zip(proposals) {
                cache.insert(*id, v);
            }
            let collected = tips.iter().map(|(id, _)| cache[id].iter().copied());
            let n_starts = starts.len();
            for s in collected.into_iter().flatten() {
                if starts.iter().any(|p| {
                    key(p) == key(&s) && norm(sub(p.point, s.point)) < 0.04 && same_visit(p, &s)
                }) {
                    continue;
                }
                if paths.iter().any(|p| {
                    key(&p[0]) == key(&s)
                        && p.iter()
                            .any(|pt| norm(sub(pt.point, s.point)) < 0.015 && same_visit(pt, &s))
                }) {
                    continue;
                }
                starts.push(s);
            }
            eprintln!("extra proposed {}", starts.len() - n_starts);
        }
        // The path list only grows. An identical start can only repeat
        // a previously traced or already rejected branch.
        starts.retain(|s| {
            region.is_none_or(|r| r.contains(s.point, s.sides))
                && attempted.insert((
                    s.sides.map(|h| {
                        (
                            h.generator,
                            h.args.map(f64::to_bits),
                            h.normal.map(f64::to_bits),
                        )
                    }),
                    s.point.map(f64::to_bits),
                    s.tangent.map(f64::to_bits),
                    s.kind as u8,
                ))
        });
        // The two directions from a start do not depend on each other.
        let arms = util::par::indices(2 * starts.len(), |i| {
            let mut errors = 0;
            let seed = starts[i / 2];
            let dir = [-1., 1.][i % 2];
            let mut v = Vec::new();
            let mut s = seed;
            let mut ds = cfg.branch[0];
            for _ in 0..1200 {
                match env.advance(s, dir * ds) {
                    Ok(Some(q)) => {
                        if norm(sub(q.point, seed.point)) < 0.4 * ds {
                            break;
                        }
                        s = q;
                        v.push(q);
                        ds = (1.5 * ds).min(cfg.branch[1]);
                    }
                    _ if ds > cfg.branch[2] => ds *= 0.5,
                    Err(_) => {
                        errors += 1;
                        break;
                    }
                    Ok(None) => break,
                }
            }
            (v, errors)
        });
        let batch = arms.chunks_exact(2).zip(&starts).map(|(arms, &seed)| {
            let (back, ahead) = (&arms[0], &arms[1]);
            let mut v = back.0.iter().rev().copied().collect::<Vec<_>>();
            v.push(seed);
            v.extend(&ahead.0);
            (v, back.1 + ahead.1)
        });
        let mut added = 0;
        for (v, errors) in batch {
            *failed += errors;
            if v.len() <= 1 {
                continue;
            }

            if let Some(i) = paths
                .iter()
                .position(|p| key(&p[0]) == key(&v[0]) && repeats(p, &v))
            {
                alternatives.push((i, v));
                continue;
            }
            paths.push(v);
            added += 1
        }
        eprintln!("{} proposed {added} added pass {pass}", starts.len());
        if added == 0 {
            return Ok(resolve_alternatives(env, paths, net, alternatives, r));
        }
        pass += 1;
    }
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

// Diagnostic copy only. A plane surrounded by a single other plane
// may have inherited the latter's hole edges on a parallel support.
// Require identical orientation, an exact loop pairing and the caller's
// source tolerance on every affected coedge, including inner loops.
fn align_insets(b: cad_kernel::topo::Brep, limit: f64) -> Result<cad_kernel::topo::Brep, String> {
    use cad_kernel::geom::Surface;
    if !(limit > 0. && limit.is_finite()) {
        return Err("align-insets requires a positive source allowance".into());
    }
    let mut faces = b.faces().to_vec();
    for (i, f) in faces.iter_mut().enumerate() {
        let Surface::Plane(mut frame) = f.surface else {
            continue;
        };
        let Some(outer) = f.loops.first() else {
            continue;
        };
        let Some(first) = outer.first() else { continue };
        let Some(side) = b.edge_uses(first.edge).iter().find(|s| s.face.index() != i) else {
            continue;
        };
        let j = side.face.index();
        let surrounding = &b.faces()[j];
        let Surface::Plane(other) = surrounding.surface else {
            continue;
        };
        if side.lp == 0
            || surrounding.loops[side.lp].len() != outer.len()
            || !outer.iter().all(|c| {
                b.edge_uses(c.edge)
                    .iter()
                    .any(|s| s.face.index() == j && s.lp == side.lp)
            })
            || norm(cross(other.z, frame.z)) > 1e-13
            || (dot(other.z, frame.z) > 0.) != (f.reversed == surrounding.reversed)
        {
            continue;
        }
        let shift = dot(other.z, sub(other.o, frame.o));
        if shift.abs() < tolerance(b.size()) || shift.abs() > limit {
            continue;
        }
        frame.o = add(frame.o, scale(other.z, shift));
        let support = Surface::Plane(frame);
        let mut worst: f64 = 0.;
        for c in f.loops.iter().flatten() {
            let edge = b.edge(c.edge);
            for k in 0..=128 {
                let t = edge.t[0] + (edge.t[1] - edge.t[0]) * k as f64 / 128.;
                let uv = c.pcurve.at(t, edge, &support, b.vertices());
                let gap = norm(sub(support.point(uv), edge.point(t, b.vertices())));
                if !gap.is_finite() {
                    return Err("nonfinite inset gap".into());
                }
                worst = worst.max(gap);
            }
        }
        if worst > limit {
            continue;
        }
        eprintln!("Aligned inset {i} to {j} by {shift:e} mm, max sampled coedge gap {worst:e} mm");
        f.surface = support;
    }
    let mut edit = b.edit();
    edit.replace_faces(faces);
    let result = edit.finish();
    result.check(limit)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_search_follows_distant_neighbors_and_allows_new_pairs_near_tips() {
        use degree::{EndUse, Junction, Network, SeamKind};
        let hit = |i| Hit {
            generator: Face(i),
            args: [0.; 3],
            normal: [0., 1., 0.],
            point: [0.; 3],
            distance: 0.,
        };
        let arm = |i| {
            let q = Seam {
                point: [10. * i as f64, 0., 0.],
                tangent: [1., 0., 0.],
                kind: SeamKind::Crossing,
                sides: [hit(i), hit(i + 1)],
            };
            vec![
                q,
                Seam {
                    point: add(q.point, [10., 0., 0.]),
                    ..q
                },
            ]
        };
        let paths = (0..4).map(arm).collect();
        let vertices = (0..4)
            .map(|arc| {
                let joint = Junction {
                    point: [10. * (arc + 1) as f64, 0., 0.],
                    gap: 0.,
                    sectors: vec![],
                };
                let mut fan = vec![EndUse {
                    arc,
                    last: true,
                    side: 0,
                }];
                if arc < 3 {
                    fan.push(EndUse {
                        arc: arc + 1,
                        last: false,
                        side: 0,
                    });
                }
                (joint, fan)
            })
            .collect();
        let mut trace = (
            paths,
            Network {
                vertices,
                ends: vec![
                    [None, Some(0)],
                    [Some(0), Some(1)],
                    [Some(1), Some(2)],
                    [Some(2), Some(3)],
                ],
                wires: vec![],
            },
        );
        let region = Region::around_open_ends(&trace).unwrap();
        assert!(region.contains([30., 0., 0.], [hit(3), hit(2)]));
        assert!(!region.contains([30., 0., 0.], [hit(3), hit(4)]));
        assert!(region.contains([0.01, 0., 0.], [hit(8), hit(9)]));
        trace.1.ends[0][0] = Some(3);
        assert!(Region::around_open_ends(&trace).is_none());
    }

    #[test]
    fn collapsed_edge_loop_preserves_the_continuing_sector() {
        use degree::{EndUse, Junction, Network, SeamKind, Wire};
        let hit = |generator| Hit {
            generator,
            args: [0., 0., 1.],
            normal: [0., 0., 1.],
            point: [0.; 3],
            distance: 0.,
        };
        let (edge, f, g) = (hit(Edge(1)), hit(Face(2)), hit(Face(3)));
        let seam = |a, b| Seam {
            kind: SeamKind::Tangent,
            sides: [a, b],
            point: [0.; 3],
            tangent: [1., 0., 0.],
        };
        let end = |arc, last, side| EndUse { arc, last, side };
        let fan = vec![
            end(0, true, 1),
            end(0, false, 0),
            end(1, false, 0),
            end(2, true, 0),
        ];
        let vertex = Junction {
            sectors: vec![f, edge, f, g],
            point: [0.; 3],
            gap: 0.,
        };
        let net = Network {
            vertices: vec![(vertex, fan)],
            ends: vec![[Some(0); 2], [Some(0), None], [None, Some(0)]],
            wires: vec![
                Wire {
                    generator: Edge(1),
                    closed: true,
                    uses: vec![end(0, false, 0)],
                },
                Wire {
                    generator: Face(2),
                    closed: false,
                    uses: vec![end(1, true, 0), end(0, false, 1), end(2, true, 1)],
                },
                Wire {
                    generator: Face(3),
                    closed: false,
                    uses: vec![end(2, false, 0), end(1, false, 1)],
                },
            ],
        };
        let paths = vec![
            vec![seam(edge, f); 2],
            vec![seam(f, g); 2],
            vec![seam(g, f); 2],
        ];
        for interior in [false, true] {
            let mut p = paths.clone();
            if interior {
                p[0].insert(1, seam(edge, f));
            } else {
                p[0][0].sides[0].args[0] += TAU;
            }
            let (kept, _) = canonicalize((p, net.clone())).unwrap();
            assert_eq!(kept.len(), 3);
        }
        let (p, n) = canonicalize((paths, net)).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(n.vertices[0].1, vec![end(0, false, 0), end(1, true, 0)]);
        assert_eq!(n.wires.len(), 2);
        assert_eq!(n.wires[0].uses, vec![end(0, true, 0), end(1, true, 1)]);
        assert_eq!(score(&n), (2, 2));
        assert!(!same_lift(f, g));
        assert!(!same_lift(
            f,
            Hit {
                args: [TAU, 0., 1.],
                ..f
            }
        ));
    }

    #[test]
    fn closure_is_scored_after_ordering_with_a_stable_tie_break() {
        // The old grid exchange improved the intermediate count
        // (179 -> 140) but regressed final closure (31 -> 45).
        let network = |ends, open| degree::Network {
            vertices: vec![],
            ends: (0..ends).map(|_| [None, Some(0)]).collect(),
            wires: (0..open)
                .map(|_| degree::Wire {
                    generator: Face(0),
                    closed: false,
                    uses: vec![],
                })
                .collect(),
        };
        let best = network(31, 31);
        assert!(!improves(&best, &network(45, 45)));
        assert!(!improves(&best, &network(31, 31)));
        assert!(improves(&best, &network(31, 30)));
        assert!(improves(&best, &network(30, 31)));
        assert_ne!(score(&network(0, 1)), (0, 0));
    }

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

//! Official brep-bench runner for `occt-rs` (pure-Rust port of OCCT 8.0.2).
//!
//! Usage:
//!     brep-bench-occt-rs CASE OUT.stl [OUT.step]
//!     brep-bench-occt-rs --version

use occt_bnd::{brep_bnd_lib, BndBox};
use occt_check::Analyzer;
use occt_geom::Surface;
use occt_gprop::{surface_properties_full, volume_properties_full};
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Builder as TopoBuilder, Face, Shape, ShapeEnum, Shell, Solid};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::process::ExitCode;

#[allow(dead_code)]
pub mod helpers;
#[allow(dead_code)]
pub mod sweep;
pub mod tumble;

type Build = fn() -> Result<Shape, Refusal>;

pub trait IntoShape {
    fn into_shape(self) -> Shape;
}

impl IntoShape for Shape {
    fn into_shape(self) -> Shape {
        self
    }
}

impl IntoShape for Solid {
    fn into_shape(self) -> Shape {
        self.into_shape()
    }
}

impl IntoShape for Shell {
    fn into_shape(self) -> Shape {
        self.into_shape()
    }
}

impl IntoShape for Vec<Shape> {
    fn into_shape(self) -> Shape {
        if self.len() == 1 {
            return self.into_iter().next().unwrap();
        }
        let comp = TopoBuilder.make_compound();
        for s in self {
            let _ = TopoBuilder.add(comp.as_shape(), &s);
        }
        comp.into_shape()
    }
}

#[derive(Debug)]
pub struct Refusal(pub String);

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for Refusal {
    fn from(s: &str) -> Self {
        Refusal(s.to_owned())
    }
}

impl From<String> for Refusal {
    fn from(s: String) -> Self {
        Refusal(s)
    }
}

macro_rules! impl_refusal_from {
    ($($t:ty),* $(,)?) => {
        $(
            impl From<$t> for Refusal {
                fn from(e: $t) -> Self {
                    Refusal(e.to_string())
                }
            }
        )*
    };
}

impl_refusal_from!(
    occt_gp::Error,
    occt_geom::Error,
    occt_topo::Error,
    occt_brepbuilder::Error,
    occt_brepbuilder2::Error,
    occt_prim::Error,
    occt_brepfill::Error,
    occt_geomfill::Error,
    occt_bop::Error,
    occt_fillet::Error,
    occt_offset::Error,
    occt_sewing::Error,
    occt_shapeupgrade::Error,
    occt_io::IoError,
    occt_gprop::Error,
    occt_feat::Error,
    occt_solidsweep::SweepError,
    occt_envelope::EnvelopeError,
);

#[allow(dead_code, unused_imports)]
mod cases {
    use super::{Build, IntoShape, Refusal};
    include!(concat!(env!("OUT_DIR"), "/cases.rs"));
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn surface_kind(surf: &Surface) -> &'static str {
    match surf {
        Surface::Plane(_) => "plane",
        Surface::Cylinder(_) => "cylinder",
        Surface::Cone(_) => "cone",
        Surface::Sphere(_) => "sphere",
        Surface::Torus(_) => "torus",
        Surface::BSpline(_) | Surface::Bezier(_) => "bspline",
        _ => "other",
    }
}

fn shape_diag(shape: &Shape) -> f64 {
    let mut bb = BndBox::new();
    if brep_bnd_lib::add(shape, &mut bb, false).is_ok() {
        if let Ok((x0, y0, z0, x1, y1, z1)) = bb.get() {
            let d = ((x1 - x0).powi(2) + (y1 - y0).powi(2) + (z1 - z0).powi(2)).sqrt();
            if d.is_finite() && d > 1e-9 {
                return d;
            }
        }
    }
    10.0
}

fn report(case: &str, shape: &Shape, out_stl: &str, out_step: Option<&str>) -> Result<String, Refusal> {
    if shape.is_null() {
        return Err("the operation left a null shape".into());
    }
    let mut has_face = false;
    let ex_check = Explorer::find(shape, ShapeEnum::Face);
    if ex_check.more() {
        has_face = true;
    }
    if !has_face {
        return Err("the operation left no faces".into());
    }

    let mut step_declined: Option<String> = None;
    if let Some(step_path) = out_step {
        match occt_io::write_step(shape, case) {
            Ok(step_txt) => {
                std::fs::write(step_path, step_txt).expect("STEP write");
                return Ok("{\"status\":\"ok\"}".to_string());
            }
            Err(e) => {
                step_declined = Some(e.to_string());
            }
        }
    }

    // Integrated adaptively to 1e-9: the fixed-order rules of `volume_properties` and
    // `surface_properties` have no error control (the volume of a screw-swept body came out
    // 5.5e-5 off, above the bench's 1e-6).
    let (vp, _) = volume_properties_full(shape, 1e-9, false)
        .map_err(|e| Refusal(format!("volume_properties_full failed: {e}")))?;
    let (sp, _) = surface_properties_full(shape, 1e-9, false)
        .map_err(|e| Refusal(format!("surface_properties_full failed: {e}")))?;
    let vol = vp.mass();
    let area = sp.mass();
    let cm = vp.centre_of_mass();
    let valid = Analyzer::new(shape, true)
        .and_then(|a| a.is_valid_shape())
        .unwrap_or(false);

    let mut faces: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ex = Explorer::find(shape, ShapeEnum::Face);
    while ex.more() {
        let face = Face::from_shape_unchecked(ex.current().clone());
        ex.next();
        if let (Some(s), _) = bt::surface(&face) {
            *faces.entry(surface_kind(&s)).or_default() += 1;
        } else {
            *faces.entry("other").or_default() += 1;
        }
    }

    let diag = shape_diag(shape);
    // relative to the solid's size and thickness, as harness/occt.py sets its own
    let lin_defl = (diag * 1e-3).min(vol.abs() / area * 1e-2).max(2e-7);
    let stl_bytes = occt_io::write_stl_binary(shape, lin_defl, 0.2)
        .map_err(|e| Refusal(format!("write_stl_binary failed: {e}")))?;
    std::fs::write(out_stl, stl_bytes).expect("STL write");

    let mut faces_json = String::from("{");
    for (i, (k, v)) in faces.iter().enumerate() {
        if i > 0 {
            faces_json.push(',');
        }
        let _ = write!(faces_json, "\"{k}\":{v}");
    }
    faces_json.push('}');

    let mut out = format!(
        "{{\"status\":\"ok\",\"volume\":{vol:?},\"area\":{area:?},\"centroid\":[{:?},{:?},{:?}],\"faces\":{faces_json},\"valid\":{valid}",
        cm.x(),
        cm.y(),
        cm.z()
    );
    if let Some(why) = step_declined {
        let _ = write!(out, ",\"step_error\":{}", json_escape(&why));
    }
    out.push('}');
    Ok(out)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn pause() {
    if std::env::var_os("BREP_BENCH_WARM").is_some() {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        extern "C" {
            fn raise(signal: std::ffi::c_int) -> std::ffi::c_int;
        }
        #[cfg(target_os = "linux")]
        const SIGSTOP: std::ffi::c_int = 19;
        #[cfg(target_os = "macos")]
        const SIGSTOP: std::ffi::c_int = 17;
        unsafe { raise(SIGSTOP) };
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn pause() {}

struct Clock {
    since: std::time::Instant,
    stopped: std::cell::Cell<Option<f64>>,
}

impl Clock {
    fn start() -> Self {
        Self {
            since: std::time::Instant::now(),
            stopped: std::cell::Cell::new(None),
        }
    }
    fn stop(&self) -> f64 {
        let s = self
            .stopped
            .get()
            .unwrap_or_else(|| self.since.elapsed().as_secs_f64());
        self.stopped.set(Some(s));
        s
    }
}

fn with_seconds(reply: String, clock: &Clock) -> String {
    let s = clock.stop();
    match reply.strip_suffix('}') {
        Some(open) => format!("{open},\"seconds\":{s:e}}}"),
        None => reply,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--version") {
        println!("occt-rs 0.1.0 (10810e4)");
        return ExitCode::SUCCESS;
    }
    let (case, out_stl, out_step) = match &args[..] {
        [case, out] => (case.as_str(), out.as_str(), None),
        [case, out, step] => (case.as_str(), out.as_str(), Some(step.as_str())),
        _ => {
            eprintln!("usage: brep-bench-occt-rs CASE OUT.stl [OUT.step] | --version");
            return ExitCode::from(2);
        }
    };
    let Some(&(_, build)) = cases::CASES.iter().find(|(id, _)| *id == case) else {
        eprintln!("no implementation of `{case}`");
        return ExitCode::from(2);
    };

    pause();
    let clock = Clock::start();
    let reply = match build().and_then(|shape| report(case, &shape, out_stl, out_step)) {
        Ok(r) => r,
        Err(e) => {
            clock.stop();
            format!("{{\"status\":\"refused\",\"reason\":{}}}", json_escape(&e.0))
        }
    };
    println!("{}", with_seconds(reply, &clock));
    pause();
    ExitCode::SUCCESS
}

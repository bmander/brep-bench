//! The kernel's own triangles of a solid as an STL file, for a run that writes no STEP.
use mechacad_kernel::{Refusal, Solid};
use std::{fmt::Write, fs, path::Path};

/// Write triangles that hold the solid's volume to 1e-2. They are drawn finer until they do: a
/// distance that suits a ball is too coarse for a thin wall.
pub fn write(solid: &Solid, path: &Path) -> Result<(), String> {
    let exact = solid.measures();
    let mut fine = exact.volume / exact.area / 10.;
    for _ in 0..8 {
        let drawn = solid.draw(fine).map_err(|e: Refusal| e.reason())?;
        let mut text = String::from("solid mechacad-kernel\n");
        let mut volume = 0.;
        for face in &drawn.faces {
            for t in &face.triangles {
                let [a, b, c] = t.map(|i| face.points[i].map(|x| x + 0.));
                let [u, v] = [b, c].map(|p| [p[0] - a[0], p[1] - a[1], p[2] - a[2]]);
                let n: [f64; 3] = std::array::from_fn(|i| {
                    let [j, k] = [(i + 1) % 3, (i + 2) % 3];
                    u[j] * v[k] - u[k] * v[j]
                });
                volume += (a[0] * n[0] + a[1] * n[1] + a[2] * n[2]) / 6.;
                let size = n
                    .iter()
                    .map(|x| x * x)
                    .sum::<f64>()
                    .sqrt()
                    .max(f64::MIN_POSITIVE);
                let [x, y, z] = n.map(|x| x / size);
                let _ = writeln!(text, "facet normal {x:?} {y:?} {z:?}\nouter loop");
                for [x, y, z] in [a, b, c] {
                    // Every digit, and zero without a sign, so that shared corners stay equal.
                    let _ = writeln!(text, "vertex {x:?} {y:?} {z:?}");
                }
                text += "endloop\nendfacet\n";
            }
        }
        if (volume - exact.volume).abs() <= 1e-2 * exact.volume {
            text += "endsolid mechacad-kernel\n";
            return fs::write(path, text).map_err(|e| e.to_string());
        }
        fine /= 4.;
    }
    Err("its triangles do not come within 1e-2 of its volume".into())
}

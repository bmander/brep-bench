//! Two-sided Bernstein transport on common knot rectangles.
//! See TangentTransport.lean. These are floating-point bounds, without
//! directed rounding. Rim cells use the identity map in the caller.
use std::slice;

type Vec3 = [f64; 3];

fn dot(x: Vec3, y: Vec3) -> f64 {
    x[0] * y[0] + x[1] * y[1] + x[2] * y[2]
}

fn maxabs(x: Vec3) -> f64 {
    x[0].abs().max(x[1].abs()).max(x[2].abs())
}

#[derive(Clone, Copy)]
struct Hull {
    mid: Vec3,
    rad: Vec3,
}

// Partial derivatives in local unit coordinates. Each scalar secant
// along the horizontal or vertical leg lies in this interval.
fn derivative(net: &[Vec3], stride: usize, m: usize, n: usize, u: bool) -> Option<Hull> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    let (step, degree, rows, cols) = if u {
        (stride, m - 1, m - 1, n)
    } else {
        (1, n - 1, m, n - 1)
    };
    for i in 0..rows {
        for j in 0..cols {
            let h = i * stride + j;
            for d in 0..3 {
                let delta = (net[h + step][d] - net[h][d]) * degree as f64;
                if !delta.is_finite() {
                    return None;
                }
                lo[d] = lo[d].min(delta);
                hi[d] = hi[d].max(delta);
            }
        }
    }
    Some(Hull {
        mid: std::array::from_fn(|d| lo[d] * 0.5 + hi[d] * 0.5),
        rad: std::array::from_fn(|d| hi[d] * 0.5 - lo[d] * 0.5),
    })
}

#[derive(Clone, Copy)]
struct Window {
    u: Hull,
    v: Hull,
    pad: [f64; 4],
}

impl Window {
    fn cell(b: &[Vec3], stride: usize, m: usize, n: usize) -> Option<Self> {
        Some(Self {
            u: derivative(b, stride, m, n, true)?,
            v: derivative(b, stride, m, n, false)?,
            pad: [0.; 4],
        })
    }
    fn include(&mut self, other: Self, sx: f64, sy: f64) -> Option<()> {
        for (dst, src, scale) in [(&mut self.u, other.u, sx), (&mut self.v, other.v, sy)] {
            for d in 0..3 {
                let lo = (dst.mid[d] - dst.rad[d]).min((src.mid[d] - src.rad[d]) * scale);
                let hi = (dst.mid[d] + dst.rad[d]).max((src.mid[d] + src.rad[d]) * scale);
                if !lo.is_finite() || !hi.is_finite() {
                    return None;
                }
                dst.mid[d] = lo * 0.5 + hi * 0.5;
                dst.rad[d] = hi * 0.5 - lo * 0.5;
            }
        }
        Some(())
    }
}

fn directed(
    a: &[Vec3],
    b: &[Vec3],
    stride: usize,
    m: usize,
    n: usize,
    window: Window,
) -> Option<f64> {
    let Window { u, v, pad } = window;
    let (uu, uv, vv) = (dot(u.mid, u.mid), dot(u.mid, v.mid), dot(v.mid, v.mid));
    let det = uu * vv - uv * uv;
    let mut bound = 0.0_f64;
    for i in 0..m {
        for j in 0..n {
            let h = i * stride + j;
            let r: Vec3 = std::array::from_fn(|d| a[h][d] - b[h][d]);
            if !r.iter().all(|x| x.is_finite()) {
                return None;
            }
            let mut best = maxabs(r);
            if best <= bound {
                continue;
            }
            let (ru, rv) = (dot(r, u.mid), dot(r, v.mid));
            // Only propose shifts by least squares. Acceptance always
            // uses the full derivative hull, even at singular points.
            let x = i as f64 / (m - 1) as f64;
            let y = j as f64 / (n - 1) as f64;
            let mut trial = |s: f64, t: f64| {
                if !s.is_finite() || !t.is_finite() {
                    return;
                }
                let s = s.clamp(-x - pad[0], 1. - x + pad[1]);
                let t = t.clamp(-y - pad[2], 1. - y + pad[3]);
                let mut e = 0.0_f64;
                for d in 0..3 {
                    let val = (r[d] - u.mid[d] * s - v.mid[d] * t).abs()
                        + u.rad[d] * s.abs()
                        + v.rad[d] * t.abs();
                    if !val.is_finite() {
                        return;
                    }
                    e = e.max(val);
                }
                best = best.min(e);
            };
            if det > 0. {
                trial((ru * vv - rv * uv) / det, (rv * uu - ru * uv) / det);
            }
            if uu > 0. {
                trial(ru / uu, 0.);
            }
            if vv > 0. {
                trial(0., rv / vv);
            }
            bound = bound.max(best);
        }
    }
    Some(bound)
}

// Mask 0 blocks transport, 1 is an eligible neighbor, 2 requests
// a bound. The caller checks continuity across internal knots.
// Derivatives on neighboring rectangles must be rescaled to the
// source rectangle's unit coordinates before taking their union.
struct Grid<'a> {
    m: usize,
    n: usize,
    x: &'a [f64],
    y: &'a [f64],
    mask: &'a [u8],
}

impl Grid<'_> {
    fn start(&self, i: usize, j: usize) -> usize {
        (i * self.m * self.y.len() + j) * self.n
    }
    fn bound(&self, a: &[Vec3], b: &[Vec3], h: usize) -> Option<f64> {
        let (m, n) = (self.m, self.n);
        let (nx, ny) = (self.x.len(), self.y.len());
        let stride = ny * n;
        let (i, j) = (h / ny, h % ny);
        let first = self.start(i, j);
        let local = Window::cell(&b[first..], stride, m, n)?;
        let score = |window| directed(&a[first..], &b[first..], stride, m, n, window);
        let mut best = score(local)?;
        let safe = |r: usize, c: usize| self.mask[r * ny + c] != 0;
        let l = if i > 0 && safe(i - 1, j) { i - 1 } else { i };
        let r = if i + 1 < nx && safe(i + 1, j) {
            i + 1
        } else {
            i
        };
        let d = if j > 0 && safe(i, j - 1) { j - 1 } else { j };
        let t = if j + 1 < ny && safe(i, j + 1) {
            j + 1
        } else {
            j
        };
        for (left, right, low, high) in [(l, r, j, j), (i, i, d, t), (l, r, d, t)] {
            if left == right && low == high {
                continue;
            }
            if !(left..=right).all(|row| (low..=high).all(|col| safe(row, col))) {
                continue;
            }
            let mut window = local;
            for row in left..=right {
                for col in low..=high {
                    if (row, col) == (i, j) {
                        continue;
                    }
                    let other = Window::cell(&b[self.start(row, col)..], stride, m, n)?;
                    window.include(other, self.x[i] / self.x[row], self.y[j] / self.y[col])?;
                }
            }
            if left < i {
                window.pad[0] = self.x[left] / self.x[i];
            }
            if right > i {
                window.pad[1] = self.x[right] / self.x[i];
            }
            if low < j {
                window.pad[2] = self.y[low] / self.y[j];
            }
            if high > j {
                window.pad[3] = self.y[high] / self.y[j];
            }
            best = best.min(score(window)?);
        }
        Some(best)
    }
}

// Caller supplies separate aligned dense [nx*m, ny*n, 3] sources,
// nx and ny positive interval lengths, [nx,ny] selection bytes and an equally sized f64 output.
#[no_mangle]
unsafe extern "C" fn trim_transport_window(
    nx: usize,
    ny: usize,
    m: usize,
    n: usize,
    a: *const Vec3,
    b: *const Vec3,
    dx: *const f64,
    dy: *const f64,
    mask: *const u8,
    out: *mut f64,
) -> bool {
    if !(2..=13).contains(&m)
        || !(2..=13).contains(&n)
        || nx == 0
        || ny == 0
        || nx > 100000000 / ny / m / n
        || a.is_null()
        || b.is_null()
        || dx.is_null()
        || dy.is_null()
        || mask.is_null()
        || out.is_null()
    {
        return false;
    }
    let len = nx * ny * m * n;
    let (a, b, mask, out) = unsafe {
        (
            slice::from_raw_parts(a, len),
            slice::from_raw_parts(b, len),
            slice::from_raw_parts(mask, nx * ny),
            slice::from_raw_parts_mut(out, nx * ny),
        )
    };
    let (x, y) = unsafe { (slice::from_raw_parts(dx, nx), slice::from_raw_parts(dy, ny)) };
    if !x.iter().chain(y).all(|&w| w.is_finite() && w > 0.) {
        return false;
    }
    let grid = Grid { m, n, x, y, mask };
    for h in 0..nx * ny {
        out[h] = 0.;
        if mask[h] != 2 {
            continue;
        }
        let Some(ab) = grid.bound(a, b, h) else {
            return false;
        };
        let Some(ba) = grid.bound(b, a, h) else {
            return false;
        };
        out[h] = ab.max(ba);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn directed(a: &[Vec3], b: &[Vec3], stride: usize, m: usize, n: usize) -> Option<f64> {
        super::directed(a, b, stride, m, n, Window::cell(b, stride, m, n)?)
    }
    #[test]
    fn reverse_and_limits() {
        let mut flat = [[0.; 3]; 6];
        for (i, p) in flat.iter_mut().enumerate() {
            *p = [(i / 2) as f64 / 2., (i % 2) as f64, 0.];
        }
        let mut bent = flat;
        for p in &mut bent[2..4] {
            p[0] += 0.05;
        }
        assert!(directed(&bent, &flat, 2, 3, 2).unwrap() < 1e-15);
        assert!((directed(&flat, &bent, 2, 3, 2).unwrap() - 0.005).abs() < 1e-14);
        bent[0][0] = -0.1;
        assert!(directed(&bent, &flat, 2, 3, 2).unwrap() >= 0.1);
        bent[2][2] = 0.2;
        assert!(directed(&bent, &flat, 2, 3, 2).unwrap() >= 0.2);
        bent[4][1] = f64::NAN;
        assert!(directed(&bent, &flat, 2, 3, 2).is_none());
    }
}

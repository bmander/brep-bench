//! A loft z 0 to 4 through three sections whose top-edge bump migrates left to right: bottom and
//! sides straight, top a cubic B-spline whose bump heights move across the sections.
use cad_kernel::build::lofted;
use cad_kernel::geom::V;
use cad_kernel::nurbs::Net;
use cad_kernel::topo::Brep;

fn net(du: usize, uknots: Vec<f64>, poles: Vec<Vec<V>>) -> Net {
    Net::of(du, 2, uknots, vec![0.0, 0.0, 0.0, 4.0, 4.0, 4.0], poles, None)
}

pub fn build() -> Result<Brep, String> {
    // control rows of the net, quadratic in z: the first and last are the sections at z = 0 and 4,
    // the middle is 2·S₂ − (S₀ + S₄)/2, so that the surface passes through the section at z = 2,
    // whose own bump heights are (0.3, 1.2, 0.3)
    let bumps = [[1.2, 0.3, 0.0], [0.0, 2.1, 0.0], [0.0, 0.3, 1.2]];
    let zs = [0.0, 2.0, 4.0];
    // bottom: (-3,0) to (3,0); right side up; top spline right to left; left side down
    let bottom = net(1, vec![0.0, 0.0, 1.0, 1.0],
                     vec![zs.iter().map(|&z| [-3.0, 0.0, z]).collect(),
                          zs.iter().map(|&z| [3.0, 0.0, z]).collect()]);
    let right = net(1, vec![0.0, 0.0, 1.0, 1.0],
                    vec![zs.iter().map(|&z| [3.0, 0.0, z]).collect(),
                         zs.iter().map(|&z| [3.0, 2.0, z]).collect()]);
    let xs = [3.0, 1.5, 0.0, -1.5, -3.0];
    let top_poles: Vec<Vec<V>> = xs.iter().enumerate().map(|(i, &x)| {
        zs.iter().enumerate().map(|(j, &z)| {
            let h = match i {
                0 | 4 => 0.0,
                1 => bumps[j][2],
                2 => bumps[j][1],
                _ => bumps[j][0],
            };
            [x, 2.0 + h, z]
        }).collect()
    }).collect();
    let top = net(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0], top_poles);
    let left = net(1, vec![0.0, 0.0, 1.0, 1.0],
                   vec![zs.iter().map(|&z| [-3.0, 2.0, z]).collect(),
                        zs.iter().map(|&z| [-3.0, 0.0, z]).collect()]);
    Ok(lofted([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 4.0],
              vec![vec![bottom, right, top, left]])?)
}

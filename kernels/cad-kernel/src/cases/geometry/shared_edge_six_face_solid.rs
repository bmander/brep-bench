//! A six-face solid assembled on shared edges: bottom rectangle, top rectangle with bowed long
//! edges, ruled long sides and planar short sides, lofted on declared shared edges.
use cad_kernel::build::lofted;
use cad_kernel::geom::V;
use cad_kernel::nurbs::Net;
use cad_kernel::topo::Brep;

fn net(du: usize, uknots: Vec<f64>, poles: Vec<Vec<V>>) -> Net {
    Net::of(du, 1, uknots, vec![0.0, 0.0, 3.0, 3.0], poles, None)
}

pub fn build() -> Result<Brep, String> {
    // loop counter-clockwise about z: front long side, right short side, back long side, left
    let front = net(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], vec![
        vec![[-3.0, -2.0, 0.0], [-3.0, -2.0, 3.0]],
        vec![[-1.0, -2.0, 0.0], [-1.0, -2.6, 3.0]],
        vec![[1.0, -2.0, 0.0], [1.0, -2.6, 3.0]],
        vec![[3.0, -2.0, 0.0], [3.0, -2.0, 3.0]],
    ]);
    let right = net(1, vec![0.0, 0.0, 1.0, 1.0], vec![
        vec![[3.0, -2.0, 0.0], [3.0, -2.0, 3.0]],
        vec![[3.0, 2.0, 0.0], [3.0, 2.0, 3.0]],
    ]);
    let back = net(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], vec![
        vec![[3.0, 2.0, 0.0], [3.0, 2.0, 3.0]],
        vec![[1.0, 2.0, 0.0], [1.0, 2.6, 3.0]],
        vec![[-1.0, 2.0, 0.0], [-1.0, 2.6, 3.0]],
        vec![[-3.0, 2.0, 0.0], [-3.0, 2.0, 3.0]],
    ]);
    let left = net(1, vec![0.0, 0.0, 1.0, 1.0], vec![
        vec![[-3.0, 2.0, 0.0], [-3.0, 2.0, 3.0]],
        vec![[-3.0, -2.0, 0.0], [-3.0, -2.0, 3.0]],
    ]);
    Ok(lofted([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 3.0],
              vec![vec![front, right, back, left]])?)
}

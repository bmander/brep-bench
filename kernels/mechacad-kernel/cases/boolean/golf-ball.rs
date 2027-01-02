{
    let [r, q, d] = dimensions("dimple-pattern", [10., 1.2, 0.6])?;
    use mechacad_kernel::{Boolean, ops};
    let phi = (1. + 5f64.sqrt()) / 2.;
    let mut vertices = Vec::new();
    for s in [-1., 1.] {
        for t in [-phi, phi] {
            vertices.extend([[0., s, t], [t, 0., s], [s, t, 0.]]);
        }
    }
    let length = |[x, y, z]: [f64; 3]| x.hypot(y).hypot(z);
    // Adjacent vertex distance is 2. All other distances exceed 3.
    let adjacent =
        |i: usize, j: usize| length(std::array::from_fn(|k| vertices[i][k] - vertices[j][k])) < 2.5;
    let mut directions = vertices.clone();
    for i in 0..vertices.len() {
        for j in 0..i {
            if !adjacent(i, j) {
                continue;
            }
            directions.push(std::array::from_fn(|k| vertices[i][k] + vertices[j][k]));
            for h in 0..j {
                if adjacent(h, i) && adjacent(h, j) {
                    directions.push(std::array::from_fn(|k| {
                        vertices[i][k] + vertices[j][k] + vertices[h][k]
                    }));
                }
            }
        }
    }
    let mut volume = _input.sphere(r)?;
    let tool = ops::sphere(q)?;
    for direction in directions {
        let center = direction.map(|v| (r + d) * v / length(direction));
        volume = crate::solid_in::combine(
            &volume,
            _input.locate(center, &tool)?,
            Boolean::Cut,
        )?;
    }
    Ok(volume)
}

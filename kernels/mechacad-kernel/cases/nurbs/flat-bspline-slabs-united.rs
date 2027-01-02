{
    let [x, y, h, a0, b0, z, u, v] =
        dimensions("stacked-slabs", [10., 10., 4., 10., 10., 3., 5., 3.])?;
    use mechacad_kernel::{Boolean, boolean, nurbs::Net};
    let slab = |base, x: &[f64], y: &[f64]| {
        let poles = x
            .iter()
            .flat_map(|&a| y.iter().map(move |&b| [a, b, h, 1.]))
            .collect();
        _input.height_field(
            base,
            Net {
                degrees: [x.len() - 1, y.len() - 1],
                columns: y.len(),
                knots: None,
                poles,
            },
        )
    };
    let a = slab(
        0.,
        &[0., x / 5., 7. * x / 10., x],
        &[0., 2. * y / 5., y / 2., y],
    )?;
    let b = slab(
        h + z,
        &[u, u + 7. * a0 / 10., u + a0],
        &[v, v + b0 / 10., v + b0],
    )?;
    boolean(&a, &b, Boolean::Union)
}

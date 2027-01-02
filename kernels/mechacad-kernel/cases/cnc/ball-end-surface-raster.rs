{
    let [x, y, h, z, wave, r, l] = dimensions("surface-raster", [100., 80., 15., 5., 4., 3., 30.])?;
    let shape = |i: i32, n: i32| {
        let k = i.rem_euclid(2 * n);
        let a = k % n;
        let b = a.min(n - a);
        let h = (std::f64::consts::PI * b as f64 / n as f64).sin();
        if k < n { h } else { -h }
    };
    let rows = (0..=40)
        .map(|k| {
            (-1..=21)
                .map(|i| wave * shape(i, 10) * shape(k, 20))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let stock = _input
        .at([0., 0., -z])?
        .block_between([0., 0., -h], [x, y, z])?;
    crate::solid_in::model(stock)?.machine(mechacad_kernel::ops::Toolpath::Parallel {
        spacing: [-x / 20., x / 20., y / 40.],
        heights: &rows,
        radius: r,
        length: l,
    })
}

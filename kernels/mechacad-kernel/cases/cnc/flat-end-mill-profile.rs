{
    let [x, y, h, w, z, a, b, f, r, l, d] = dimensions(
        "cross-track",
        [120., 90., 15., 80., 70., 30., 30., 6., 3., 20., 9.],
    )?;
    use mechacad_kernel::ops::blend::{EndMill, Run};
    let [u, v, p, q] = [(x - w) / 2., (x + w) / 2., (x - a) / 2., (x + a) / 2.];
    let [j, k, m, n] = [(y - z) / 2., (y + z) / 2., (y - b) / 2., (y + b) / 2.];
    let cross = [
        [p, j],
        [q, j],
        [q, m],
        [v, m],
        [v, n],
        [q, n],
        [q, k],
        [p, k],
        [p, n],
        [u, n],
        [u, m],
        [p, m],
    ];
    let guide = Run::rounded(&cross.map(|q| (q, f)))?;
    let cutter = EndMill {
        radius: r,
        corner: 0.,
        length: l,
    };

    let stock = _input.block_between([0., 0., -h], [x, y, 0.])?;
    crate::solid_in::model(stock)?.machine(mechacad_kernel::ops::Toolpath::Contour {
        guide: &guide,
        cutter,
        levels: &[-d / 3., -2. * d / 3., -d],
    })
}

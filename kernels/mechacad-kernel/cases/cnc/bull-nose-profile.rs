{
    let [x, y, h, a, b, f, r, c0, l, z] = dimensions(
        "lobed-track",
        [60., 60., 16., 30., 40., 12., 4., 1.5, 25., 10.],
    )?;
    use mechacad_kernel::ops::blend::{Carrier::*, EndMill, Run};
    let mut arcs = Vec::new();
    let d = (a * a + b * b - a * b * 3_f64.sqrt()).sqrt();
    for k in 0..6 {
        let (s, c) = (k as f64 * std::f64::consts::PI / 3.).sin_cos();
        arcs.push(Circle([x + a * c, y + a * s], f));
        arcs.push(Join(f - d));
    }
    let guide = Run::tangent(&arcs)?;
    let cutter = EndMill {
        radius: r,
        corner: c0,
        length: l,
    };

    let stock = _input.block_between([0., 0., -h], [2. * x, 2. * y, 0.])?;
    crate::solid_in::model(stock)?.machine(mechacad_kernel::ops::Toolpath::Contour {
        guide: &guide,
        cutter,
        levels: &[-0.4 * z, -0.8 * z, -z],
    })
}

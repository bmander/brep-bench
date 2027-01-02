{
    use crate::solid_in::Parallel as _;
    let [r, h, m, d] = dimensions("oblique-drum", [3., 10., 1. / 3_f64.sqrt(), 1.0])?;
    let q = mechacad_kernel::ops::CircularStock {
        frame: _input,
        radius: r,
        ends: [[0., 0., -h], [m, 0., 0.]],
    };
    q.parallel(d, mechacad_kernel::ops::Join::Round)
}

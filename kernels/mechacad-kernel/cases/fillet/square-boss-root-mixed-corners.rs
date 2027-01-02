{
    let [x, y, side, t, h, a, f] = dimensions("raised-rect", [40., 30., 16., 5., 10., 3., 2.])?;
    let (p, q, u, v) = (
        (x - side) / 2.,
        (x + side) / 2.,
        (y - side) / 2.,
        (y + side) / 2.,
    );
    use mechacad_kernel::ops::blend::{Region, Run};
    let runs = Run::rounded(&[([p, u], a), ([q, u], a), ([q, v], a), ([p, v], a)])?;
    crate::solid_in::rim(
        _input,
        &runs,
        [t, t + h],
        Region::Raised {
            low: [0., 0.],
            high: [x, y],
            floor: 0.,
        },
        [f, 0.],
    )
}

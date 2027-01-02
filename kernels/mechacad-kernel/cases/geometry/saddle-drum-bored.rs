{
    let [r, h, k, a] = dimensions("drilled-saddle", [8., 10., 0.125, 3.])?;
    use mechacad_kernel::{nurbs::Net, ops::trim_below};
    let span = r * 1.25;
    let rise = k * span * span;
    let patch = Net {
        degrees: [1, 1],
        columns: 2,
        knots: Some([
            vec![-span, -span, span, span],
            vec![-span, -span, span, span],
        ]),
        poles: vec![
            [-span, -span, h + rise, 1.],
            [-span, span, h - rise, 1.],
            [span, -span, h - rise, 1.],
            [span, span, h + rise, 1.],
        ],
    };
    let blank = _input.cylinder_between(r, 0., 2. * h)?;
    let drum = trim_below(&blank, &patch)?;
    let tool = _input.cylinder_between(a, -1., 2. * h + 1.)?;
    mechacad_kernel::boolean(&drum, &tool, mechacad_kernel::Boolean::Cut)
}

{
    let [r, h, k] = dimensions("saddle", [8., 10., 0.125])?;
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
    trim_below(&blank, &patch)
}

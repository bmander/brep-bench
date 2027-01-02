{
    let [r, h, k, w] = dimensions("saddle-level", [8., 10., 0.125, 10.])?;
    use mechacad_kernel::{nurbs::Net, ops::trim_below};
    let patch = Net {
        degrees: [1, 1],
        columns: 2,
        knots: Some([vec![-w, -w, w, w], vec![-w, -w, w, w]]),
        poles: vec![
            [-w, -w, h + k * w * w, 1.],
            [-w, w, h - k * w * w, 1.],
            [w, -w, h - k * w * w, 1.],
            [w, w, h + k * w * w, 1.],
        ],
    };
    let blank = _input.cylinder_between(r, 0., 2. * h)?;
    let drum = trim_below(&blank, &patch)?;
    let upper = _input.half_space([0., 0., h], [0., 0., -1.])?;
    crate::solid_in::combine(&drum, upper, mechacad_kernel::Boolean::Cut)
}

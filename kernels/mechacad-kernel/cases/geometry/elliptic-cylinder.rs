{
    let [a, b, h] = dimensions("elliptic-drum", [5., 3., 10.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    use std::f64::consts::FRAC_1_SQRT_2 as W;
    let ellipse = Segment::spline(
        2,
        vec![
            [a, 0., 1.],
            [a, b, W],
            [0., b, 1.],
            [-a, b, W],
            [-a, 0., 1.],
            [-a, -b, W],
            [0., -b, 1.],
            [a, -b, W],
            [a, 0., 1.],
        ],
    );
    extrude(&Profile::new(_input, vec![ellipse])?, [0., 0., h])
}

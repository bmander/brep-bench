{
    let [wide, deep, k, h] = dimensions("blend-of-seven", [10., 8., 3., 6.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    // Powers of t in X and Y, as the case gives them.
    let x = [0., 1., 0., 0., 0., -9. / 5., 2., -4. / 7.];
    let y = [0., 0., 0., 2., -1., 0., 0., 0.];
    let choose = |n: usize, k: usize| (0..k).fold(1., |c, i| c * (n - i) as f64 / (i + 1) as f64);
    let bezier = |c: [f64; 8]| -> [f64; 8] {
        std::array::from_fn(|i| (0..=i).map(|k| choose(i, k) / choose(7, k) * c[k]).sum())
    };
    let (x, y) = (bezier(x), bezier(y));
    let start = wide - k * x[7];
    let mut poles = (0..8).map(|i| [start + k * x[i], k * y[i], 1.]).collect::<Vec<_>>();
    (poles[0], poles[7]) = ([start, 0., 1.], [wide, k, 1.]);
    let outline = Profile::new(_input, vec![
        Segment::line([0., 0.], [start, 0.]),
        Segment::spline(7, poles),
        Segment::line([wide, k], [wide, deep]),
        Segment::line([wide, deep], [0., deep]),
        Segment::line([0., deep], [0., 0.]),
    ])?;
    extrude(&outline, [0., 0., h])
}

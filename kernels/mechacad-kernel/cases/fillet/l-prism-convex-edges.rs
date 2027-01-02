{
    let [x, y, a, b, h, t] = [9., 7., 3., 3., 5., 1.];
    crate::solid_in::convex(
        _input,
        &[[0., 0.], [x, 0.], [x, b], [a, b], [a, y], [0., y]],
        h,
        t,
    )
}

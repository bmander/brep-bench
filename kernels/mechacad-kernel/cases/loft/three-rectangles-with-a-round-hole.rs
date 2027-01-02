{
    let [a, b, r, c, d, s, e, f, t, h, k] = dimensions("three-levels", [40., 40., 10., 30., 22., 5., 44., 42., 12., 12., 24.])?;
    use mechacad_kernel::ops::{Profile, loft};
    let level = |x: f64, y: f64, r: f64| {
        Ok([Profile::rectangle(_input, [x / 2., y / 2.])?, Profile::disk(_input, r)?])
    };
    let [low, mid, top] = [level(a, b, r)?, level(c, d, s)?, level(e, f, t)?];
    loft(&[(0., &low), (h, &mid), (h + k, &top)])
}

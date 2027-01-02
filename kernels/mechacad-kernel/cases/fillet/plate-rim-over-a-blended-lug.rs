{
    let [x, y, corner, r, b, h, f] = dimensions("lug-rim", [40., 25., 10., 9., 8., 13., 2.])?;
    use mechacad_kernel::ops::blend::{Carrier::*, Region, Run};
    let north = Line([0., 1.], y);
    let plan = Run::tangent(&[
        Line([0., -1.], y),
        Join(corner),
        Line([1., 0.], x),
        Join(corner),
        north,
        Join(-b),
        Circle([0., y], r),
        Join(-b),
        north,
        Join(corner),
        Line([-1., 0.], x),
        Join(corner),
    ])?;
    crate::solid_in::rim(_input, &plan, [0., h], Region::Prism, [f, 0.])
}

{
    let [a, b, x, y, h, t] = dimensions("hole-outline-round", [6., 3., 15., 10., 4., 1.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    crate::solid_in::guide(
        _input,
        &Guide::Ellipse([a, b]),
        [0., h],
        Region::Through {
            low: [-x, -y],
            high: [x, y],
        },
        Blend::Round { radius: t },
    )
}

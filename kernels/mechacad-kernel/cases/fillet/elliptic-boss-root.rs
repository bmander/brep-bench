{
    let [a, b, x, y, z, h, t] = dimensions("boss-outline-round", [10., 6., 20., 15., 4., 6., 2.])?;
    use mechacad_kernel::ops::blend::{Blend, Guide, Region};
    crate::solid_in::guide(
        _input,
        &Guide::Ellipse([a, b]),
        [z, z + h],
        Region::Raised {
            low: [-x, -y],
            high: [x, y],
            floor: 0.,
        },
        Blend::Round { radius: t },
    )
}

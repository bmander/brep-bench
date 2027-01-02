{
    let [x, y, a, b, t, z, h] = dimensions("tray-floor", [40., 30., 25., 15., 4., 6., 10.])?;
    use mechacad_kernel::ops::blend::{Region, Run};
    let outline = Run::rounded(&[([-a, -b], t), ([a, -b], t), ([a, b], t), ([-a, b], t)])?;
    crate::solid_in::rim(
        _input,
        &outline,
        [z, z + h],
        Region::Pocket {
            low: [-x, -y],
            high: [x, y],
            floor: 0.,
        },
        [t, 0.],
    )
}

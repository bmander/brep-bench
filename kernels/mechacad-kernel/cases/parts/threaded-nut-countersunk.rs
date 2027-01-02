{
    let [major, pitch, flat, h, lip] = dimensions("ridge-nut", [3., 1., 5., 5.2, 0.24])?;
    use mechacad_kernel::Screw;
    let s = 3f64.sqrt();
    let r = major - pitch * 5. * s / 16.;
    let x = 2. * flat / s;
    let mouth = major + lip;
    let hex = [
        [x, 0.],
        [x / 2., flat],
        [-x / 2., flat],
        [-x, 0.],
        [-x / 2., -flat],
        [x / 2., -flat],
    ];
    let a = (mouth - major) / s;
    let b = (mouth - r) / s;
    let tool = Screw {
        plane: _input,
        radii: [r, major],
        widths: [0.25 * pitch, 0.875 * pitch],
        pitch,
        ends: [a, h - a],
    };
    let stock =
            mechacad_kernel::ops::extrude(&mechacad_kernel::ops::Profile::polygon(_input, &hex)?, [0., 0., h])?;
        crate::solid_in::model(stock)?.thread(
            tool,
            &[
                [mouth, mouth, 0.],
                [major, major, a],
                [major, r, b],
                [major, r, h - b],
                [major, major, h - a],
                [mouth, mouth, h],
            ],
            true,
            None,
        )
}

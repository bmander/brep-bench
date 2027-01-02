{
    let [major, pitch, h, point, first, shoulder] =
        dimensions("ridge-point", [3., 1., 16., 0.2, 0.5, 3.])?;
    use mechacad_kernel::Screw;
    let r = major - pitch * 5. * 3f64.sqrt() / 16.;
    let t = h - point;
    let plane = _input.in_axes([-1., 0., 0.], [0., -1., 0.])?;
    let tool = Screw {
        plane,
        radii: [r, major],
        widths: [0.75 * pitch, 0.125 * pitch],
        pitch,
        ends: [first, t],
    };
    let stock = plane.cylinder_between(major, 0., h)?;
        crate::solid_in::model(stock)?.thread(
            tool,
            &[
                [major, major, 0.],
                [major, major, first],
                [r, major, shoulder],
                [r, major, t - (major - r)],
                [r, r, t],
                [r - point, r - point, h],
            ],
            false,
            None,
        )
}

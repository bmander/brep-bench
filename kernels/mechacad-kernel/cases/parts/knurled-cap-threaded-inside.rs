{
    let [
        outer,
        raised,
        inner_um,
        depth_um,
        pitch,
        t,
        h,
        clearance,
        relief,
        lead,
        band,
    ] = dimensions(
        "ridge-knurl",
        [14.75, 0.3, 13850., 1050., 2.7, 1.2, 6.8, 2., 1.6, 1., 8.2],
    )?;
    // Subtract in drawing units before rounding the root to millimetres.
    let root = (inner_um - depth_um) / 1000.;
    let inner = inner_um / 1000.;
    let depth = depth_um / 1000.;
    use mechacad_kernel::{
        Screw,
        ops::Knurl,
    };
    let s = Screw {
        plane: _input.at([0., 0., clearance])?,
        radii: [root, inner],
        widths: [(pitch / 4.), (pitch / 4.) + depth * 2. / 3f64.sqrt()],
        pitch,
        ends: [0., h],
    };
    let knurl = Knurl {
        count: 90,
        levels: [-lead, band],
        trace: &[
            [0.5, outer],
            [0.625, outer + raised],
            [0.875, outer + raised],
            [1., outer],
        ],
    };
    let stock = s
            .plane
            .cylinder_between(outer + raised, -clearance, h + relief + t)?;
        crate::solid_in::model(stock)?.thread(
            s,
            &[
                [inner, inner, -clearance],
                [inner, root, 0.],
                [inner, root, h],
                [inner, inner, h + relief],
            ],
            true,
            Some(knurl),
        )
}

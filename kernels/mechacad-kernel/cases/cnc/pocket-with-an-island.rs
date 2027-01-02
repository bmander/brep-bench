{
    let [
        x,
        y,
        h,
        u,
        v,
        f,
        a,
        island,
        r,
        l,
        z,
        orbit,
        b,
        depth,
        margin,
        drill,
        point,
        bore,
    ] = dimensions(
        "raster-island",
        [
            160., 110., 20., 25., 25., 7., 60., 20., 5., 30., 12., 6., 3., 6., 8., 4., 4., 10.,
        ],
    )?;
    let islands = [[a, y / 2., island]];
    let pocket_levels = [-z / 3., -2. * z / 3., -z];
    let orbit_levels = [-depth / 2., -depth];
    let drill_levels = [-bore / 2., -bore, -bore - point];
    use mechacad_kernel::ops::Machining::*;
    use mechacad_kernel::ops::blend::EndMill;
    let passes = (0..15)
        .map(|k| v + (y - 2. * v) * (1. + 4. * k as f64) / 60.)
        .collect::<Vec<_>>();
    let mut cuts = vec![
        Raster {
            bounds: [[u, v], [x - u, y - v]],
            corner: f,
            islands: &islands,
            lines: &passes,
            tool: EndMill {
                radius: r,
                length: l,
                corner: 0.,
            },
            levels: &pocket_levels,
        },
        Orbit {
            center: [a, y / 2.],
            radius: orbit,
            tool: EndMill {
                radius: b,
                length: l,
                corner: 0.,
            },
            levels: &orbit_levels,
        },
    ];
    for center in [
        [margin, margin],
        [x - margin, margin],
        [x - margin, y - margin],
        [margin, y - margin],
    ] {
        cuts.push(Peck {
            center,
            radius: drill,
            length: l,
            point,
            levels: &drill_levels,
        });
    }

    let stock = _input.block_between([0., 0., -h], [x, y, 0.])?;
    crate::solid_in::model(stock)?.machine(mechacad_kernel::ops::Toolpath::Passes(&cuts))
}

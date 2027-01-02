{
    use mechacad_kernel::ops::Profile;
    // NIST MBE PMI CTC-01. Dimensions in millimetres.
    use crate::stock::{W, outline, slot};
    use mechacad_kernel::ops::{Border::*, Drill, Foot, PolygonPad};
    let [
        foot_hole,
        drill,
        drill_length,
        opening,
        apothem,
        pad,
        root,
        bevel,
        thickness,
    ] = dimensions(
        "machined-plate",
        [17.5, 10., 45., 12.5, 50., 50., 5., 5., 50.],
    )?;
    let p = Placement::IDENTITY;
    let foot = |x: f64, y: f64| -> Result<_, Refusal> {
        Ok(Drop(Foot {
            corner: [250. * x, 125. * y],
            signs: [x, y],
            size: [150., 100.],
            end_radius: 50.,
            curved: [true, !(x > 0. && y > 0.)],
            waist: 25.,
            depth: 50.,
            root: 10.,
            openings: vec![slot(p, 325. * x, [175. * y, 175. * y], foot_hole)?],
        }))
    };
    let d = 3f64.sqrt();
    let a = 110. - 50. / d;
    let b = 110. + 50. / d;
    let g = 5. * d;
    let holes = [-30., 30.].map(|x| Drill {
        center: [x + a, 25.],
        radius: drill,
        length: drill_length,
        point_height: drill / 59f64.to_radians().tan(),
    });
    let perimeter = vec![
        foot(1., 1.)?,
        Line([225., 125.]),
        Line([192.5, 125.]),
        Arc([192.5, 110.], [182.5, 110.]),
        Line([182.5, 100.]),
        Arc([117.5, 100.], [117.5, 110.]),
        Line([107.5, 110.]),
        Line([107.5, 125.]),
        Line([-107.5, 125.]),
        Arc([-107.5, 110.], [-117.5, 110.]),
        Line([-117.5, 100.]),
        Arc([-182.5, 100.], [-182.5, 110.]),
        Line([-192.5, 110.]),
        Line([-192.5, 125.]),
        foot(-1., 1.)?,
        Line([-400., 115.]),
        foot(-1., -1.)?,
        Line([-225., -125.]),
        Line([-b, -125.]),
        Arc([-110. - g, -90.], [-110., -95.]),
        Line([-110. + g, -90.]),
        Drilled([-a, -125.], holes.to_vec()),
        Line([a, -125.]),
        Arc([110. - g, -90.], [110., -95.]),
        Line([110. + g, -90.]),
        Line([b, -125.]),
        foot(1., -1.)?,
        Line([400., -115.]),
    ];
    let mut openings = vec![];
    for x in [-160., 160.] {
        for y in [-45., 45.] {
            openings.push(slot(p, x, [y, y], opening)?)
        }
    }
    openings.push(Profile::new(
        p,
        outline(
            &[
                [-325., -20.],
                [-245., -20.],
                [-225., 0.],
                [-245., 20.],
                [-325., 20.],
                [-345., 0.],
            ],
            &[
                (1, [-225., -20.], W),
                (2, [-225., 20.], W),
                (4, [-345., 20.], W),
                (5, [-345., -20.], W),
            ],
        ),
    )?);
    openings.push(Profile::new(
        p,
        outline(
            &[
                [245., -25.],
                [325., -25.],
                [335., -15.],
                [335., 15.],
                [325., 25.],
                [245., 25.],
                [235., 15.],
                [235., -15.],
            ],
            &[
                (1, [335., -25.], W),
                (3, [335., 25.], W),
                (5, [235., 25.], W),
                (7, [235., -25.], W),
            ],
        ),
    )?);
    let pads = vec![PolygonPad {
        center: [0., 57.735 - 100. / d],
        sides: 6,
        apothem,
        height: pad,
        root,
        chamfer: bevel,
    }];
    let blank = _input.block_between([-400., -225., -thickness - 50.], [400., 225., pad])?;
        crate::solid_in::model(blank)?.mill_plate(perimeter, openings, pads)}

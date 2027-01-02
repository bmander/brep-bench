{
    let [w, top, low] = dimensions("parabolic-vaults", [3., 5., 2.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    // Under a parabola from the top down to the low sides, drawn upright and extruded sideways.
    let vault = |normal: [f64; 3], across: [f64; 3]| {
        let side = _input.at(normal.map(|v| -w * v))?.oriented(normal, across)?;
        let up = side.vector([0., 1., 0.])[2] * _input.vector([0., 0., 1.])[2];
        let s = up.signum();
        let mut edges = vec![
            Segment::line([-w, 0.], [w, 0.]),
            Segment::line([w, 0.], [w, low * s]),
            Segment::spline(2, vec![[w, low * s, 1.], [0., (2. * top - low) * s, 1.], [-w, low * s, 1.]]),
            Segment::line([-w, low * s], [-w, 0.]),
        ];
        if s < 0. {
            edges = vec![
                Segment::line([w, 0.], [-w, 0.]),
                Segment::line([-w, 0.], [-w, low * s]),
                Segment::spline(2, vec![[-w, low * s, 1.], [0., (2. * top - low) * s, 1.], [w, low * s, 1.]]),
                Segment::line([w, low * s], [w, 0.]),
            ];
        }
        extrude(&Profile::new(side, edges)?, [0., 0., 2. * w])
    };
    let first = vault([0., 1., 0.], [1., 0., 0.])?;
    let second = vault([1., 0., 0.], [0., 1., 0.])?;
    crate::solid_in::combine(&first, &second, mechacad_kernel::Boolean::Common)
}

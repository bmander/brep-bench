{
    let [s] = dimensions("crossing-dies", [1.])?;
    use mechacad_kernel::ops::{Axis, Profile, Segment, revolve};
    let half = _input.oriented([0., -1., 0.], [1., 0., 0.])?;
    let die = |sign: f64| {
        // Bézier poles of both polynomials over -1..1.
        let r = [3.2, 3.2, 4., 4., 4.8, 4.8].map(|r| r * s);
        let z = [-1., 0.2, 0.2, -0.2, -0.2, 1.].map(|cube| (2. + sign * 2. / 3. * cube) * s);
        let top = (0..6).rev().map(|i| [r[i], z[i], 1.]).collect::<Vec<_>>();
        let (a, b) = ([r[0], z[0]], [r[5], z[5]]);
        let outline = Profile::new(half, vec![
            Segment::line([a[0], 0.], [b[0], 0.]),
            Segment::line([b[0], 0.], b),
            Segment::spline(5, top),
            Segment::line(a, [a[0], 0.]),
        ])?;
        revolve(&outline, Axis::Y, std::f64::consts::TAU)
    };
    crate::solid_in::combine(&die(-1.)?, &die(1.)?, mechacad_kernel::Boolean::Union)
}

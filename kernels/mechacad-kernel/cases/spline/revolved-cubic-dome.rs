{
    use mechacad_kernel::ops::{Axis, Profile, Segment, revolve};
    let [a, b, c] = dimensions("cubic-cap", [4., 1., 9.])?;
    let r = c + (b * c).sqrt() - a + b;
    let y = 2. * (a * b).sqrt();
    let h = y + (a * c).sqrt();
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let edges = vec![
        Segment::line([0., 0.], [r, 0.]),
        Segment::spline(
            3,
            vec![[r, 0., 1.], [r + a - b, y, 1.], [c, h, 1.], [0., h, 1.]],
        ),
        Segment::line([0., h], [0., 0.]),
    ];
    revolve(&Profile::new(plane, edges)?, Axis::Y, std::f64::consts::TAU)
}

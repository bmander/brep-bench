{
    use crate::wall::{cubic, reversed};
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    let low = cubic([[0., 0.], [3., -0.4], [6., -0.4], [9., 0.]]);
    let high = cubic([[0., 2.], [3., 2.4], [6., 2.4], [9., 2.]]);
    // One unit out of each end of a side, along its tangent there.
    let beyond = |end: [f64; 3], next: [f64; 3]| {
        let d = [end[0] - next[0], end[1] - next[1]];
        let size = d[0].hypot(d[1]);
        [end[0] + d[0] / size, end[1] + d[1] / size, 1.]
    };
    let close = |x: f64, from: [[f64; 3]; 2], to: [[f64; 3]; 2], s: f64| {
        let first = vec![from[0], beyond(from[0], from[1]), [x, 1. - s, 1.], [x, 1., 1.]];
        let second = vec![[x, 1., 1.], [x, 1. + s, 1.], beyond(to[0], to[1]), to[0]];
        [Segment::spline(3, first), Segment::spline(3, second)]
    };
    let [right, up] = close(10., [low[3], low[2]], [high[3], high[2]], 1.);
    let [left, down] = close(-1., [high[0], high[1]], [low[0], low[1]], -1.);
    let edges = vec![Segment::spline(3, low), right, up, Segment::spline(3, reversed(high)), left, down];
    extrude(&Profile::new(_input, edges)?, [0., 0., 2.])
}

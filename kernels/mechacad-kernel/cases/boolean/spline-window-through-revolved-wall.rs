{
    use crate::wall::{annulus, drawn};
    use mechacad_kernel::{Boolean, ops::{Profile, Segment, extrude}};
    let wall = annulus(_input, drawn())?;
    let plane = _input.at([1., 0., 0.])?.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let low = vec![[-0.6, 1.2, 1.], [-0.2, 1., 1.], [0.2, 1., 1.], [0.6, 1.2, 1.]];
    let high = vec![[0.6, 2.8, 1.], [0.2, 3., 1.], [-0.2, 3., 1.], [-0.6, 2.8, 1.]];
    let edges = vec![
        Segment::spline(3, low),
        Segment::line([0.6, 1.2], [0.6, 2.8]),
        Segment::spline(3, high),
        Segment::line([-0.6, 2.8], [-0.6, 1.2]),
    ];
    let window = extrude(&Profile::new(plane, edges)?, [0., 0., 4.])?;
    crate::solid_in::combine(&wall, &window, Boolean::Cut)
}

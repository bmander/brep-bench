{
    use crate::wall::{annulus, drawn};
    use mechacad_kernel::{Boolean, ops::{Profile, Segment, extrude}};
    let wall = annulus(_input, drawn())?;
    // The plane y = 0 with z before x, so that it faces along y.
    let plane = _input.in_axes([0., 0., 1.], [1., 0., 0.])?;
    let left = drawn().into_iter().map(|[x, z, w]| [z, x, w]).collect();
    let edges = vec![
        Segment::spline(3, left),
        Segment::line([4., 3.], [4., 5.]),
        Segment::line([4., 5.], [0., 5.]),
        Segment::line([0., 5.], [0., 3.]),
    ];
    let fin = extrude(&Profile::new(plane, edges)?, [0., 0., 2.])?;
    let root = _input.block_between([2.5, -1., 0.], [5., 0., 4.])?;
    let rooted = crate::solid_in::combine(&wall, &root, Boolean::Union)?;
    crate::solid_in::combine(&rooted, &fin, Boolean::Union)
}

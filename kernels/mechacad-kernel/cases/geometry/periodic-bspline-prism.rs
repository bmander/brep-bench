{
    let [r, h] = dimensions("quadratic-prism", [10., 10.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    let edge = Segment::periodic_quadratic(&[[r, r], [-r, r], [-r, -r], [r, -r]])?;
    extrude(&Profile::new(_input, vec![edge])?, [0., 0., h])
}

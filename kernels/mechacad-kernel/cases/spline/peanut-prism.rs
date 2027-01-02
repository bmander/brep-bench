{
    let [a, b, c, d, e, g, h] = dimensions("pinched-outline", [14., 12., 8., 4., 6., 2.625, 10.])?;
    use mechacad_kernel::ops::{Profile, Segment, extrude};
    let curve = Segment::periodic_cubic(&[
        [a, 0.],
        [b, c],
        [d, e],
        [0., -g],
        [-d, e],
        [-b, c],
        [-a, 0.],
        [-b, -c],
        [-d, -e],
        [0., g],
        [d, -e],
        [b, -c],
    ])?;
    extrude(&Profile::new(_input, vec![curve])?, [0., 0., h])
}

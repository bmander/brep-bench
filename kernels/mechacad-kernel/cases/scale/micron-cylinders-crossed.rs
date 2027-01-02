{
    let [r, u, v] = dimensions("steinmetz-common", [3. * 0.001, 10. * 0.001, 10. * 0.001])?;
    use mechacad_kernel::{Boolean, Placement, boolean};

    let p = Placement::IDENTITY;
    let frame = _input;
    let x = p.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let y = p.in_axes([0., 0., 1.], [1., 0., 0.])?;
    let first = x.cylinder_between(r, -u, u)?;
    let b = y.cylinder_between(r, -v, v)?;
    boolean(frame.member(&first), frame.member(&b), Boolean::Common)
}

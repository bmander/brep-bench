{
    let [r, u, v] = dimensions("steinmetz-common", [3. * 1., 10. * 1., 10. * 1.])?;
    use mechacad_kernel::{Boolean, Placement, boolean};

    let p = Placement::IDENTITY;
    let frame = _input.at([600000., -800000., 0.])?;
    let frame = frame.oriented([6., 2., -3.], [2., 3., 6.])?;
    let x = p.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let y = p.in_axes([0., 0., 1.], [1., 0., 0.])?;
    let first = x.cylinder_between(r, -u, u)?;
    let b = y.cylinder_between(r, -v, v)?;
    boolean(frame.member(&first), frame.member(&b), Boolean::Common)
}

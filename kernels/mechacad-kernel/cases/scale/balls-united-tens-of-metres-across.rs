{
    let [r, q, d] = dimensions("balls-union", [5. * 10000., 4. * 10000., 7. * 10000.])?;
    use mechacad_kernel::{Boolean, Placement, boolean};
    let k = d / 7.;
    let p = Placement::IDENTITY;
    let frame = _input;
    let first = p.sphere(r)?;
    let b = p.at([2. * k, 3. * k, 6. * k])?.sphere(q)?;
    boolean(frame.member(&first), frame.member(&b), Boolean::Union)
}

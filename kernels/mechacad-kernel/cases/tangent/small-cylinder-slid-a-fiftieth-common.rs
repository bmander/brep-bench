{
    let [r, h, d] = dimensions("slid-common", [0.00075, 0.0015, 0.000015])?;
    use mechacad_kernel::{Boolean, ops};
    let part = ops::cylinder(r, h)?;
    let a = _input.instance(&part);
    let b = _input.locate([d, 0., 0.], &part)?;
    crate::solid_in::combine(a, b, Boolean::Common)
}

{
    let [r, h, q, z, t] = dimensions("drum-sleeve", [5., 10., 7., 2., 6.])?;
    use mechacad_kernel::{Boolean, boolean};
    let drum = _input.cylinder(r, h)?;
    let outer = _input.cylinder_between(q, z, z + t)?;
    let bore = _input.ruled_circles([0., r, z], [0., r, z + t])?;
    let sleeve = boolean(&outer, &bore, Boolean::Cut)?;
    boolean(&drum, &sleeve, Boolean::Union)
}

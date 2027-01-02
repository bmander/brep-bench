{
    let [c, r] = dimensions("three-quarter-ring", [10., 3.])?;
    use mechacad_kernel::{Boolean, boolean};
    let q = _input.in_axes([0., 1., 0.], [-1., 0., 0.])?;
    let first = _input.torus(c, r)?;
    let second = q.torus(c, r)?;
    let upper = _input.half_space([0.; 3], [0., 0., -1.])?;
    let right = q.half_space([0.; 3], [0., 1., 0.])?;
    let a = boolean(&first, upper, Boolean::Common)?;
    let b = boolean(&second, right, Boolean::Common)?;
    crate::solid_in::combine(&a, &b, Boolean::Union)
}

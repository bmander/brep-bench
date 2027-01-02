{
    let [r] = dimensions("three-quarter-ball", [5.])?;
    use mechacad_kernel::{Boolean, boolean};
    let q = _input.in_axes([0., 1., 0.], [0., 0., 1.])?;
    let first = _input.sphere(r)?;
    let second = q.sphere(r)?;
    let upper = _input.half_space([0.; 3], [0., 0., -1.])?;
    let right = q.half_space([0.; 3], [0., 0., -1.])?;
    let a = boolean(&first, upper, Boolean::Common)?;
    let b = boolean(&second, right, Boolean::Common)?;
    crate::solid_in::combine(&a, &b, Boolean::Union)
}

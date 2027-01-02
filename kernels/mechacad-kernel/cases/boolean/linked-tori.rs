{
    let [c, r] = dimensions("linked-rings", [3., 0.5])?;
    use mechacad_kernel::Boolean;
    let a = _input.torus(c, r)?;
    let q = _input.in_axes([1., 0., 0.], [0., 0., -1.])?;
    let b = q.torus(c, r)?;
    crate::solid_in::combine(&a, q.locate([c, 0., 0.], &b)?, Boolean::Union)
}

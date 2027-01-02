{
    let [r, q, u, x, y, z] = dimensions("sphere-chain-half", [5., 4., 3., 7., 3., 4.])?;
    use mechacad_kernel::{Boolean, Placement};
    let p = Placement::IDENTITY;
    let a = p.sphere(r)?;
    let b = p.at([x, 0., 0.])?.sphere(q)?;
    let c = p.at([x + y, z, 0.])?.sphere(u)?;
    let pair = crate::solid_in::combine(&a, &b, Boolean::Union)?;
    let chain = crate::solid_in::combine(
        _input.member(&pair),
        _input.member(&c),
        Boolean::Union,
    )?;
    let above = _input.half_space([0.; 3], [0., 0., -1.])?;
    crate::solid_in::combine(&chain, above, Boolean::Common)
}

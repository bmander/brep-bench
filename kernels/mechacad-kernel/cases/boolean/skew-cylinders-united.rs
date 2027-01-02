{
    let [r, h, x, y, z, l] = dimensions("skew-drums", [7.5, 15., 10., 8., 5., 30.])?;
    use mechacad_kernel::{Boolean, Placement};
    let p = Placement::IDENTITY;
    let first = p.cylinder_between(r, -h, h)?;
    let oblique = p.at([-x, -y, z])?.oriented([6., 3., -1.], [0., 0., 1.])?;
    let second = oblique.cylinder_between(r, 0., l)?;
    crate::solid_in::combine(
        _input.member(&first),
        _input.member(&second),
        Boolean::Union,
    )
}

{
    let [a0, z, wire, p, x, y, start, r, h] =
        dimensions("coil-rod", [7., 0.75, 0.5, 2.5, 2.5, 6.5, 0.5, 2., 15.])?;
    use mechacad_kernel::{Boolean, Placement, boolean_general};
    let a = Placement::IDENTITY.screw_disk([a0, z], wire, p, 2)?;
    let b = Placement::from_plane([x, -y, start], [-1., 2.5, 1.], [1., 0., 0.])?.cylinder(r, h)?;
    boolean_general(_input.member(&a), _input.member(&b), Boolean::Union)
}

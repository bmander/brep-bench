{
    let [a, b, r, h, lean, t] = dimensions("leaning-tub", [15., 10., 5., 15., 5., 2.])?;
    use crate::solid_in::Wall;
    use mechacad_kernel::ops::{Join, Opening, Profile, extrude_drafted};
    let foot = Profile::rounded_rectangle(_input, [a, b], r)?;
    extrude_drafted(&foot, &[], h, -lean.to_radians())?.wall(-t, &[Opening::Top], Join::Sharp)
}

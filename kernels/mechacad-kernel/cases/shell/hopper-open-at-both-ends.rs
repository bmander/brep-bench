{
    let [a, b, c, e, h, t] = dimensions("hopper", [20., 20., 15., 5., 30., 2.])?;
    use crate::solid_in::Wall;
    use mechacad_kernel::ops::{Join, Opening, Profile, loft};
    let low = Profile::rectangle(_input, [a, b])?;
    let high = Profile::rectangle(_input, [c, e])?;
    loft(&[(0., &[low]), (h, &[high])])?.wall(-t, &[Opening::Bottom, Opening::Top], Join::Sharp)
}

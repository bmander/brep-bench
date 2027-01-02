{
    use crate::solid_in::Wall;
    let [t] = parameters("spheroid-tips", [("thickness", 2.)])?;
    _input.ellipsoid([4., 4., 10.])?.wall(-t, &[], mechacad_kernel::ops::Join::Round)
}

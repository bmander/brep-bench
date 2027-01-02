{
    let forward = crate::crossed::tumbled(_input, false)?;
    let reverse = crate::crossed::tumbled(_input, true)?;
    crate::solid_in::combine(&forward, &reverse, mechacad_kernel::Boolean::Common)
}

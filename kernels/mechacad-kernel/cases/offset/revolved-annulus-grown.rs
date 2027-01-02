{
    let wall = crate::wall::annulus(_input, crate::wall::through())?;
    crate::because(
        "the kernel's offset declines this ring, whose outer wall is a revolved spline",
        crate::solid_in::model(wall)?.offset(0.25),
    )
}

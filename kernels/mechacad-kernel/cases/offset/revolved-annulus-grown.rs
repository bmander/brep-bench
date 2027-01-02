{
    let wall = crate::wall::annulus(_input, crate::wall::through())?;
    crate::solid_in::model(wall)?.offset(0.25)
}

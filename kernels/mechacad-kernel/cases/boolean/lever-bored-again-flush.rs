{
    let [bore, hub, h, long, half, low, t] = dimensions("lever-bored", [8., 12., 20., 40., 5., 5., 10.])?;
    use mechacad_kernel::Boolean::{Cut, Union};
    let bore = _input.cylinder_between(bore, -1., h + 1.)?;
    let hub = crate::solid_in::combine(&_input.cylinder(hub, h)?, &bore, Cut)?;
    let arm = _input.block_between([0., -half, low], [long, half, low + t])?;
    let lever = crate::solid_in::combine(&hub, &arm, Union)?;
    crate::solid_in::combine(&lever, &bore, Cut)
}

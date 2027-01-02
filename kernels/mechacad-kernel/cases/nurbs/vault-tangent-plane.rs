{
    let [span, rise, eaves] = dimensions("barrel-vault", [12., 6., 10.])?;
    use mechacad_kernel::{Boolean, boolean};
    let vault = include!("../../src/barrel.rs");
    boolean(
        &vault(_input, false)?,
        _input.half_space([0., 0., eaves + rise], [0., 0., 1.])?,
        Boolean::Common,
    )
}

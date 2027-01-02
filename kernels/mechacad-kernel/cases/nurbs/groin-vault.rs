{
    let [span, rise, eaves] = [12., 6., 10.];
    use mechacad_kernel::{Boolean, boolean};
    let vault = include!("../../src/barrel.rs");
    boolean(
        &vault(_input, false)?,
        &vault(_input, true)?,
        Boolean::Common,
    )
}

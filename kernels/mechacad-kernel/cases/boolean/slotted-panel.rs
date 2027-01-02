{
    let [t, half, r] = dimensions("slotted-panel", [3., 4., 2.])?;
    use mechacad_kernel::ops::{Profile, extrude};
    let mut panel = _input.block(200., 120., t)?;
    for i in 0..12 {
        for j in 0..9 {
            let at = _input.at([12. + 16. * f64::from(i), 12. + 12. * f64::from(j), -1.])?;
            let slot = extrude(&Profile::rounded_rectangle(at, [half, 0.], r)?, [0., 0., t + 2.])?;
            panel = crate::solid_in::combine(&panel, &slot, mechacad_kernel::Boolean::Cut)?;
        }
    }
    Ok(panel)
}

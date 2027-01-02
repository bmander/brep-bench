{
    use crate::pipes::rod;
    use mechacad_kernel::Boolean;
    // Four arms of pipe, mitred where they meet in the planes x = y and x = -y.
    let corners = [[20., -20.], [20., 20.], [-20., 20.], [-20., -20.]];
    let arm = |k: usize| {
        let pipe = crate::solid_in::combine(
            &rod(_input, k % 2, [0.; 3], 5., [-15., 15.])?,
            &rod(_input, k % 2, [0.; 3], 4., [-16., 16.])?,
            Boolean::Cut,
        )?;
        let quarter = [[0., 0.], corners[k], corners[(k + 1) % 4]];
        let quarter = _input.at([0., 0., -6.])?.extrude(&quarter, 12.)?;
        crate::solid_in::combine(&pipe, &quarter, Boolean::Common)
    };
    let mut cross = arm(0)?;
    for k in 1..4 {
        cross = crate::solid_in::combine(&cross, &arm(k)?, Boolean::Union)?
    }
    Ok(cross)
}

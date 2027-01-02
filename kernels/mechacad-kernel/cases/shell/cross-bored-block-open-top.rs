{
    use crate::pipes::rod;
    use mechacad_kernel::Boolean;
    // An open box, the walls about both bores, and the bores.
    let mut body = _input.block_between([-5.; 3], [5.; 3])?;
    let room = _input.block_between([-4.5; 3], [4.5, 4.5, 6.])?;
    body = crate::solid_in::combine(&body, &room, Boolean::Cut)?;
    for (r, end, op) in [(2.5, 4.75, Boolean::Union), (2., 6., Boolean::Cut)] {
        for axis in 0..2 {
            let tool = rod(_input, axis, [0.; 3], r, [-end, end])?;
            body = crate::solid_in::combine(&body, &tool, op)?
        }
    }
    Ok(body)
}

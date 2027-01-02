{
    let [t, r] = dimensions("ten-thousand", [2., 1.5])?;
    let mut drills = vec![];
    for i in 0..100 {
        for j in 0..100 {
            let at = _input.at([2. + 4. * f64::from(i), 2. + 4. * f64::from(j), 0.])?;
            drills.push(at.cylinder_between(r, -1., t + 1.)?);
        }
    }
    mechacad_kernel::boolean(&_input.block(400., 400., t)?, &drills[..], mechacad_kernel::Boolean::Cut)
}

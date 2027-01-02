{
    use crate::pipes::{bored, rod};
    use mechacad_kernel::Boolean;
    let middle = [0.; 3];
    let mut stock = bored(_input, 5., 2., &[(middle, 0), (middle, 1), (middle, 2)])?;
    // The moved sides and bores leave a void in each corner of the cube.
    for corner in 0..8 {
        let far: [f64; 3] = std::array::from_fn(|i| if corner >> i & 1 == 0 { 3.25 } else { -3.25 });
        let near = far.map(|x| x * 0.25);
        let low = std::array::from_fn(|i| far[i].min(near[i]));
        let high = std::array::from_fn(|i| far[i].max(near[i]));
        let mut void = _input.block_between(low, high)?;
        for axis in 0..3 {
            let tube = rod(_input, axis, middle, 3.75, [-6., 6.])?;
            void = crate::solid_in::combine(&void, &tube, Boolean::Cut)?
        }
        stock = crate::solid_in::combine(&stock, &void, Boolean::Cut)?
    }
    Ok(stock)
}

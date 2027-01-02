{
    use mechacad_kernel::Boolean;
    // The block less the boxes, with every wall moved into the material.
    let maze = |wall: f64| {
        let mut stock = _input.block_between([wall; 3], [16. - wall, 12. - wall, 10. - wall])?;
        for [low, high] in [
            [[2., 7., 3.], [5., 10., 6.]],
            [[0., 3., 2.], [16., 5., 4.]],
            [[7., 2., 2.], [9., 6., 10.]],
            [[11., 0., 7.], [13., 12., 10.]],
            [[0., 0., 6.], [3., 4., 10.]],
            [[12., 8., 0.], [16., 12., 4.]],
        ] {
            let tool = _input.block_between(low.map(|x| x - wall), high.map(|x| x + wall))?;
            stock = crate::solid_in::combine(&stock, &tool, Boolean::Cut)?
        }
        Ok::<_, mechacad_kernel::Refusal>(stock)
    };
    crate::solid_in::combine(&maze(0.)?, &maze(1.)?, Boolean::Cut)
}

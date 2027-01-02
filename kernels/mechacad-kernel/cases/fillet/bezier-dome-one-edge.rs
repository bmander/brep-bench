{
    let p = dimensions(
        "round-patch",
        [
            20., 20., 4., 6., 7., 5., 6., 14., 12., 7., 5., 13., 16., 8., 3., 6., 8., 6., 1.,
        ],
    )?;

    let heights = std::array::from_fn(|i| std::array::from_fn(|j| p[2 + i * 4 + j]));
    crate::solid_in::height(_input, [p[0], p[1]], heights, p[18])
}

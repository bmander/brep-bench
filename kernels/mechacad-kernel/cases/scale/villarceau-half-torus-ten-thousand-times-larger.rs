{
    let [c, r] = dimensions("villarceau", [50000., 30000.])?;
    use mechacad_kernel::{Boolean, boolean};

    let ring = _input.torus(c, r)?;
    let below = _input.half_space(
        [0.; 3],
        [-r / 10000., 0., ((c - r) * (c + r)).sqrt() / 10000.],
    )?;
    boolean(&ring, below, Boolean::Common)
}

{
    use crate::solid_in::Parallel as _;
    use mechacad_kernel::Boolean::{Cut, Union};
    // With one bore and no post neither the pitch nor the rise has a say.
    let [bores, posts, pitch, rise] = drawn([("bores", 1.), ("posts", 0.), ("pitch", 12.), ("rise", 2.)])?;
    let [x, y, h, r, d] = parameters("bored-through", [
        ("length", 20.), ("width", 20.), ("thickness", 4.), ("radius", 3.), ("growth", 1.),
    ])?;
    let mut plate = _input.block_between([-x / 2., -y / 2., 0.], [x / 2., y / 2., h])?;
    let n = bores + posts;
    for k in 0..n as usize {
        let at = _input.at([(k as f64 - (n - 1.) / 2.) * pitch, 0., 0.])?;
        plate = if (k as f64) < bores {
            crate::solid_in::combine(&plate, &at.cylinder_between(r, -1., h + 1.)?, Cut)?
        } else {
            crate::solid_in::combine(&plate, &at.cylinder_between(r, h, h + rise)?, Union)?
        };
    }
    plate.parallel(d, mechacad_kernel::ops::Join::Round)
}

{
    let [x, y, h, r, z] = dimensions("tip-block", [10., 10., 4., 3., 3.])?;
    use mechacad_kernel::{Boolean, Placement};
    let tilt = Placement::from_plane([0.; 3], [1., 0.3, 3.], [1., 0., 0.])?;
    let tool = tilt.frustum(0., r, z)?;
    let stock = _input.block_between([-x, -y, -h], [x, y, 0.])?;
    crate::solid_in::combine(&stock, _input.member(&tool), Boolean::Union)
}

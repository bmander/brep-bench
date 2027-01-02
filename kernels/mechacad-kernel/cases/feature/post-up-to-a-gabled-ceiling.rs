{
    let [y, r] = dimensions("gable-post", [20., 4.])?;
    use mechacad_kernel::{Boolean, ops::{Path, Profile, sweep}};
    // Drawn seen along y, so that the frame runs toward -z of its plane.
    let side = _input.at([0., y, 0.])?.oriented([0., -1., 0.], [1., 0., 0.])?;
    let outer = Profile::polygon(side, &[[0., 0.], [36., 0.], [36., 30.], [0., 30.]])?;
    let opening = Profile::polygon(side, &[[4., 4.], [32., 4.], [32., 20.], [20., 25.], [4., 13.]])?;
    let frame = sweep(&outer, &[opening], Path::Line { length: y })?;
    // Above the ceiling the post runs on inside the frame.
    let post = _input.at([18., y / 2., 0.])?.cylinder_between(r, 4., 27.)?;
    crate::solid_in::combine(&frame, &post, Boolean::Union)
}

{
    let [h, r] = dimensions("keyed-rotor", [12., 1.])?;
    use mechacad_kernel::ops::{Path, Profile, sweep};
    let outline = [[-4., -3.], [4., -3.], [4., 3.], [1., 3.], [1., 2.], [-1., 2.], [-1., 3.], [-4., 3.]];
    let way = Path::Curve {
        degree: 1,
        knots: &[0., 0., 1., 1.],
        poles: &[[0., 0., 0.], [0., 0., h]],
        twist: 270f64.to_radians(),
    };
    sweep(&Profile::polygon(_input, &outline)?, &[Profile::disk(_input, r)?], way)
}

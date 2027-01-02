{
use crate::solid_in::Wall;
    let [r, c, d] = dimensions("pipe-half-turn", [2., 6., 0.5])?;
    use mechacad_kernel::ops::{Join, Opening, Path, Profile, sweep};
    let path = Path::Arc {
        radius: c,
        angle: std::f64::consts::PI,
    };
    let outer = Profile::disk(_input, r)?;
    sweep(&outer, &[], path)?.wall(-d, &[Opening::Start, Opening::End], Join::Round)
}

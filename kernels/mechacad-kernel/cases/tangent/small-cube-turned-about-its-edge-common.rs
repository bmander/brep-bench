{
    let [r, angle] = dimensions("turn-corner", [0.001, 1.2])?;
    use mechacad_kernel::{
        Boolean,
        ops::{Profile, extrude},
    };
    let corners = [[0., 0.], [r, 0.], [r, r], [0., r]];
    let (s, c) = angle.to_radians().sin_cos();
    let turned = corners.map(|[x, y]| [c * x - s * y, s * x + c * y]);
    let a = extrude(&Profile::polygon(_input, &corners)?, [0., 0., r])?;
    let b = extrude(&Profile::polygon(_input, &turned)?, [0., 0., r])?;
    crate::solid_in::combine(&a, &b, Boolean::Common)
}

{
    let [r, angle] = dimensions("turn-square", [5., 0.001])?;
    use mechacad_kernel::{
        Boolean,
        ops::{Profile, extrude},
    };
    let corners = [[-r, -r], [r, -r], [r, r], [-r, r]];
    let (s, c) = angle.to_radians().sin_cos();
    let turned = corners.map(|[x, y]| [c * x - s * y, s * x + c * y]);
    let a = extrude(&Profile::polygon(_input, &corners)?, [0., 0., 2. * r])?;
    let b = extrude(&Profile::polygon(_input, &turned)?, [0., 0., 2. * r])?;
    crate::solid_in::combine(&a, &b, Boolean::Union)
}

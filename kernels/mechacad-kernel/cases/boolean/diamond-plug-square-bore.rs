{
    let [x, r, q, h] = dimensions("square-plug", [2., 1., 1.5, 1.])?;
    use mechacad_kernel::{
        Boolean,
        ops::{Profile, extrude},
    };
    let block = _input.block_between([-x, -x, 0.], [x, x, h])?;
    let bore = _input.block_between([-r, -r, 0.], [r, r, h])?;
    let stock = crate::solid_in::combine(&block, &bore, Boolean::Cut)?;
    let outline = Profile::polygon(_input, &[[q, 0.], [0., q], [-q, 0.], [0., -q]])?;
    let plug = extrude(&outline, [0., 0., h])?;
    crate::solid_in::combine(&stock, &plug, Boolean::Union)
}

{
    let [p, q, h, lean, radius] = dimensions("taper-rounded", [12., 8., 20., 15., 4.])?;
    use mechacad_kernel::ops::blend::{Blend, Corner, EdgeSet};
    let part = crate::solid_in::model(crate::stock::tapered(_input, [p, q], h, lean)?)?;
    let all = EdgeSet::new(part.edges()).corner(Corner::Rolling);
    part.fillet_edges(all, Blend::Round { radius })
}

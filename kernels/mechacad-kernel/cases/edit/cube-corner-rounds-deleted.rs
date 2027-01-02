{
    let [x, f] = dimensions("unround-cube", [10., 2.])?;
    use mechacad_kernel::ops::blend::{Blend,EdgeSet};
    let sharp=crate::solid_in::model(_input.block(x,x,x)?)?;
    let stock=sharp.fillet_edges(EdgeSet::at_vertex(&sharp,[x;3]),Blend::Round{radius:f})?;
    crate::solid_in::delete_faces(stock, |part| mechacad_kernel::FaceSet::curved(part))
}

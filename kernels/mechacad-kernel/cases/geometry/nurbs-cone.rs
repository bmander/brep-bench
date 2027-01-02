{
    let [r, _, h] = dimensions("frustum", [5., 0., 10.])?;
    _input.nurbs_cone(r, h)
}

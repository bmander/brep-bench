{
    let [r, q, t, p] = dimensions("vault-post", [20., 18., 2., 3.])?;
    let blank = _input.capped_vessel([r, q], [-t, 0., 0.], &[])?;
        crate::solid_in::model(blank)?.extrude_to_roof(&[[p, 0.]])
}

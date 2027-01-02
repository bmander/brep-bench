{
    use mechacad_kernel::{FaceSet, ops::Draft};
    let [x, y, h, neutral, slope] = parameters("sides-drafted", [
        ("length", 20.), ("width", 12.), ("height", 10.), ("neutral", 0.), ("slope", 85.),
    ])?;
    let part = crate::solid_in::model(_input.block(x, y, h)?)?;
    let law = Draft { neutral, angle: (90. - slope).to_radians() };
    part.draft_faces(FaceSet::between_caps(&part)?, law)
}

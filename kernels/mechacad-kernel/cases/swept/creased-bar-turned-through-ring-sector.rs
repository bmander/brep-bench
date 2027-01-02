{
    let [
        c0,
        w0,
        z0,
        sector,
        start,
        sweep,
        length,
        extent,
        side,
        tilt,
        draft,
    ] = dimensions(
        "sector-crease",
        [10., 2., 1., 60., 140., 140., 3., 4., 2., 20., 2.],
    )?;
    use mechacad_kernel::{
        Boolean, Operand, Placement, boolean,
        ops::{Axis, Motion, Profile, revolve},
    };
    let plane = _input.in_axes([1., 0., 0.], [0., 0., 1.])?;
    let blank = Profile::polygon(
        plane,
        &[[c0 - w0, -z0], [c0 + w0, -z0], [c0 + w0, z0], [c0 - w0, z0]],
    )?;
    let stock = revolve(&blank, Axis::Y, sector.to_radians())?;
    let (s, c) = tilt.to_radians().sin_cos();
    let frame = Placement::from_plane([0.; 3], [0., s, c], [1., 0., 0.])?;
    let mut vertices = vec![];
    for h in [-extent, 0., extent] {
        let d = h.abs() * draft.to_radians().tan();
        let (a, b, w) = (c0 + d, c0 + length - d, side - d);
        vertices.extend([[a, -w, h], [b, -w, h], [b, w, h], [a, w, h]]);
    }
    let mut faces = vec![[3, 2, 1, 0], [8, 9, 10, 11]];
    for k in [0, 4] {
        for i in 0..4 {
            let j = (i + 1) % 4;
            faces.push([k + i, k + j, k + j + 4, k + i + 4]);
        }
    }
    let loops = faces.iter().map(|q| q.as_slice()).collect::<Vec<_>>();
    let tool = frame.convex_polyhedron(&vertices, &loops)?;
    let motion = Motion::TurnInterval([-start.to_radians(), sweep.to_radians()]);
    boolean(
        &stock,
        Operand::Swept(&tool, Motion::InStock(&motion)),
        Boolean::Cut,
    )
}

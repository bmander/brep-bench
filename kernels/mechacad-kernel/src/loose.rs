//! Loose flat faces as a STEP file, which is what the kernel's sewing reads.
use mechacad_kernel::{Build, Point, Refusal, sew_step_bytes};

/// Sew flat faces, each given by its corners alone and sharing nothing with
/// the others. The faces turn the same way about the solid, seen from outside.
pub fn sew(faces: &[Vec<Point>], tolerance: f64) -> Build {
    let apart = |a: Point, b: Point| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
    if faces.is_empty()
        || (faces.iter()).any(|f| {
            f.len() < 3 || (0..f.len()).any(|i| apart(f[i], f[(i + 1) % f.len()]) <= tolerance)
        })
    {
        return Err(Refusal::InvalidInput);
    }
    let mut rows = vec![];
    let mut add = |row: String| {
        rows.push(row);
        format!("#{}", rows.len())
    };
    let triple = |p: Point| format!("({:?},{:?},{:?})", p[0], p[1], p[2]).replace('e', "E");
    let less = |a: Point, b: Point| std::array::from_fn(|i| a[i] - b[i]);
    let unit = |p: Point| {
        let size = p.iter().map(|x| x * x).sum::<f64>().sqrt();
        p.map(|x| x / size)
    };
    let mm = add("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))".into());
    let rad = add("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))".into());
    let sr = add("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())".into());
    let near = add(format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-9),{mm},'distance_accuracy_value','')"
    ));
    let context = add(format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(({near})) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT(({mm},{rad},{sr})) REPRESENTATION_CONTEXT('','3D'))"
    ));
    let mut skins = vec![];
    for corners in faces {
        let [a, b, .., d] = corners[..] else {
            return Err(Refusal::InvalidInput);
        };
        let n = corners.len();
        let points: Vec<_> = corners
            .iter()
            .map(|&p| add(format!("CARTESIAN_POINT('',{})", triple(p))))
            .collect();
        let ends: Vec<_> = points
            .iter()
            .map(|p| add(format!("VERTEX_POINT('',{p})")))
            .collect();
        let mut uses = vec![];
        for i in 0..n {
            let j = (i + 1) % n;
            let way = add(format!(
                "DIRECTION('',{})",
                triple(unit(less(corners[j], corners[i])))
            ));
            let way = add(format!("VECTOR('',{way},1.)"));
            let line = add(format!("LINE('',{},{way})", points[i]));
            let edge = add(format!("EDGE_CURVE('',{},{},{line},.T.)", ends[i], ends[j]));
            uses.push(add(format!("ORIENTED_EDGE('',*,*,{edge},.T.)")));
        }
        let (u, v): (Point, Point) = (less(b, a), less(d, a));
        let normal = unit(std::array::from_fn(|i| {
            let [j, k] = [(i + 1) % 3, (i + 2) % 3];
            u[j] * v[k] - u[k] * v[j]
        }));
        let normal = add(format!("DIRECTION('',{})", triple(normal)));
        let along = add(format!("DIRECTION('',{})", triple(unit(u))));
        let frame = add(format!(
            "AXIS2_PLACEMENT_3D('',{},{normal},{along})",
            points[0]
        ));
        let plane = add(format!("PLANE('',{frame})"));
        let ring = add(format!("EDGE_LOOP('',({}))", uses.join(",")));
        let bound = add(format!("FACE_OUTER_BOUND('',{ring},.T.)"));
        skins.push(add(format!("ADVANCED_FACE('',({bound}),{plane},.T.)")));
    }
    let shell = add(format!("OPEN_SHELL('',({}))", skins.join(",")));
    let model = add(format!("SHELL_BASED_SURFACE_MODEL('',({shell}))"));
    add(format!(
        "MANIFOLD_SURFACE_SHAPE_REPRESENTATION('',({model}),{context})"
    ));
    let mut text = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
         FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
    );
    for (i, row) in rows.iter().enumerate() {
        text += &format!("#{}={row};\n", i + 1)
    }
    text += "ENDSEC;\nEND-ISO-10303-21;\n";
    let sewn = sew_step_bytes(text.as_bytes(), tolerance);
    // The kernel also calls a boundary invalid that has no faces, or an edge within the tolerance.
    // Those are turned away above, so here it means that the faces don't close.
    if matches!(sewn, Err(Refusal::InvalidBoundary)) {
        crate::OPEN.set(true);
        return crate::because("the faces sewn do not close within the tolerance", sewn);
    }
    sewn
}

/// Two halves of a block without the faces at the gap between them, sewn.
pub fn halves(p: mechacad_kernel::Placement, gap: f64) -> Build {
    let mut faces = vec![];
    for [a, b] in [[0., 5. - gap / 2.], [5. + gap / 2., 10.]] {
        let outer = if a == 0. { a } else { b };
        let near = [
            [[a, 0., 0.], [a, 10., 0.], [b, 10., 0.], [b, 0., 0.]],
            [[a, 0., 10.], [b, 0., 10.], [b, 10., 10.], [a, 10., 10.]],
            [[a, 0., 0.], [b, 0., 0.], [b, 0., 10.], [a, 0., 10.]],
            [[a, 10., 0.], [a, 10., 10.], [b, 10., 10.], [b, 10., 0.]],
            [
                [outer, 0., 0.],
                [outer, 10., 0.],
                [outer, 10., 10.],
                [outer, 0., 10.],
            ],
        ];
        for corners in near {
            faces.push(
                (corners.iter())
                    .map(|&c| p.point(c))
                    .collect::<Result<Vec<_>, _>>()?,
            )
        }
    }
    sew(&faces, 1e-6)
}

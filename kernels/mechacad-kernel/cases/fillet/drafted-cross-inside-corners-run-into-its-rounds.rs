{
    use mechacad_kernel::ops::{
            Draft,
            blend::{Blend, Corner, EdgeSet, Region},
        };
        let law = Blend::Round { radius: 8. };
        let bar = |a: f64, b: f64| {
            let body = mechacad_kernel::Placement::IDENTITY.draft_sides(
                &[[-a, -b], [a, -b], [a, b], [-a, b]],
                [0., 40.],
                &[],
                Region::Prism,
                Draft {
                    neutral: 0.,
                    angle: 2_f64.to_radians(),
                },
            )?;
            {let part=crate::solid_in::model(body)?; part.fillet_edges(EdgeSet::new(part.edges()).corner(Corner::Rolling),law)}
        };
        let stock = mechacad_kernel::boolean(&bar(60., 20.)?, &bar(20., 60.)?, mechacad_kernel::Boolean::Union)?
            .placed(_input)?;
        let part = crate::solid_in::model(stock)?;
        // The bars cross on x = ±y, as far from one arm's end as the next's.
        let arms = [[60., 0.], [0., 60.], [0., -60.]].map(|[x, y]| _input.point([x, y, 0.]));
        let [a, b, c] = arms;
        let far = |p: [f64; 3], q: [f64; 3]| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>();
        let level = |p, q, r| (far(p, q) - far(p, r)).abs() < 1e-6;
        let (a, b, c) = (a?, b?, c?);
        let creases = part
            .edges()
            .filter(|e| e.ends().iter().all(|&p| level(p, a, b) || level(p, a, c)));
        part.fillet_edges(EdgeSet::new(creases), law)
}

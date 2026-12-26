//! Sweep the keyed rotor with a helical guide and cut its stationary bore.

use crate::helpers::*;
use crate::sweep::thread_path;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_brepfill::TypeOfContact;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let corners = [
        (-4.0, -3.0),
        (4.0, -3.0),
        (4.0, 3.0),
        (1.0, 3.0),
        (1.0, 2.0),
        (-1.0, 2.0),
        (-1.0, 3.0),
        (-4.0, 3.0),
    ];
    let pts: Vec<Pnt> = corners.iter().map(|&(x, y)| Pnt::new(x, y, 0.0)).collect();
    let rim = polygon_wire(&pts)?;
    let spine_edge = MakeEdge::from_points(&Pnt::new(0.0, 0.0, 0.0), &Pnt::new(0.0, 0.0, 12.0))?
        .edge()?
        .clone();
    let spine = MakeWire::from_edges(&[spine_edge])?.wire()?.clone();
    let mut sweep = MakePipeShell::new(&spine);
    let guide = thread_path(16.0, 0.0, 0.0, 270.0, 5.0)?;
    sweep.set_mode_auxiliary_spine(&guide, false, TypeOfContact::NoContact)?;
    sweep.set_tolerance(1e-8, 1e-8, 1e-7);
    sweep.set_max_degree(14);
    sweep.add(rim.as_shape(), false, false)?;
    sweep.build()?;
    if !sweep.is_done() || !sweep.make_solid()? {
        return Err("could not close the helix-guided sweep of the notched section".into());
    }
    drilled(sweep.shape(), 0.0, 0.0, 1.0, -1.0, 13.0)
}

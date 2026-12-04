//! Fixtures shared by the checked-trace acceptance tests.
use aequitas::systems::si::quantities::{Dimensionless, Length, ReciprocalLength};
use hyperion_photon_mc::{photon::Photon, transport::*};

pub struct Slab {
    pub cells: [Option<Material>; 3],
    pub boundary: Boundary,
}

impl Medium for Slab {
    fn material(&self, [x, _, _]: Cell) -> Option<Material> {
        self.cells[x]
    }

    fn exterior(&self, _: Cell, _: Option<Cell>, _: usize, _: bool) -> Boundary {
        self.boundary
    }
}

#[derive(Default)]
pub struct Tallies {
    pub segments: Vec<(Cell, Length, Dimensionless)>,
    pub absorbed: Vec<(Cell, Dimensionless)>,
}

impl Observer for Tallies {
    fn segment(&mut self, cell: Cell, _: Material, length: Length, weight: Dimensionless) {
        self.segments.push((cell, length, weight));
    }

    fn absorb(&mut self, cell: Cell, weight: Dimensionless) {
        self.absorbed.push((cell, weight));
    }
}

pub fn packet_and_grid() -> (Grid, Photon) {
    (
        Grid {
            shape: [3, 1, 1],
            spacing: [Length::from_base(1.0); 3],
        },
        Photon {
            position: [0.5; 3].map(Length::from_base),
            direction: [1.0, 0.0, 0.0].map(Dimensionless::from_base),
            weight: Dimensionless::from_base(1.0),
        },
    )
}

pub fn material(absorption: f64, extinction: f64, g: f64, index: f64) -> Material {
    Material {
        absorption: ReciprocalLength::from_base(absorption),
        extinction: ReciprocalLength::from_base(extinction),
        anisotropy: Dimensionless::from_base(g),
        index: Dimensionless::from_base(index),
    }
}

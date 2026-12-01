/// Photon state vector
#[derive(Clone, Debug)]
pub struct Photon {
    pub position: [f64; 3],
    pub direction: [f64; 3],
    pub weight: f64,
}

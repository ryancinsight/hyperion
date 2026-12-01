//! Optical radiative transfer on Cartesian voxels. Caller supplies the material
//! field, source, random stream and tallies. All lengths must share one unit.
pub mod grid;
pub mod interfaces;
pub mod photon;
pub mod scatter;
pub mod transport;

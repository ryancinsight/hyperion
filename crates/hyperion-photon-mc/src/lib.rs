#![deny(missing_docs)]
//! Optical radiative transfer on Cartesian voxels. Caller supplies the material
//! field, source, random stream and tallies. Aequitas converts caller units to canonical SI before flight integration.
pub mod grid;
pub mod interfaces;
pub mod photon;
pub mod scatter;
pub mod transport;

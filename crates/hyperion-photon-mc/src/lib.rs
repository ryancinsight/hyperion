#![deny(missing_docs)]
//! Optical radiative transfer on Cartesian voxels. Caller supplies the material
//! field, source, random stream and tallies. Aequitas converts caller units to canonical SI before flight integration.
use tyche_core::{Counter, Seed, SplitMix64, UserDomain};

pub mod grid;
pub mod interfaces;
pub mod photon;
pub mod scatter;
pub mod transport;

/// Compile-time domain tag separating optical photon Monte Carlo draws from other Tyche streams.
pub const PHOTON_MC_DOMAIN: u64 = 0x4859_5045_5249_4F4E;

/// Uniform `[0, 1)` scalar stream consumed by photon transport, scattering, and Fresnel sampling.
pub trait UniformStream {
    /// Return the next uniform binary64 sample in `[0, 1)`.
    fn next_unit(&mut self) -> f64;
}

/// Deterministic counter-addressed uniform stream backed by `tyche-core` (`SplitMix64`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhotonStream {
    seed: Seed,
    index: u64,
    draw: u64,
}

impl PhotonStream {
    /// Construct a stream from a 64-bit seed at index `0` and draw `0`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self::with_index(seed, 0)
    }

    /// Construct a stream from a 64-bit seed and logical stream index at draw `0`.
    #[must_use]
    pub const fn with_index(seed: u64, index: u64) -> Self {
        Self {
            seed: Seed::new(seed),
            index,
            draw: 0,
        }
    }

    /// Return the next logical draw coordinate without advancing the stream.
    #[must_use]
    pub const fn draw(&self) -> u64 {
        self.draw
    }
}

impl UniformStream for PhotonStream {
    #[inline]
    fn next_unit(&mut self) -> f64 {
        let draw = self.draw;
        self.draw = draw.wrapping_add(1);
        Counter::<UserDomain<PHOTON_MC_DOMAIN>, SplitMix64>::unit::<f64>(
            self.seed, self.index, draw,
        )
    }
}

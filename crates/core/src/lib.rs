//! EFECT: the empirical characteristic function equality convergence test.
//!
//! EFECT (Sego et al. 2026, <https://doi.org/10.1038/s44260-026-00094-y>) quantifies whether
//! the results of a stochastic simulation are reproducible. Two samples of results are
//! compared through their empirical characteristic functions (ECFs): the EFECT error is the
//! largest distance of the ECFs over the transform variable, the simulation times and the
//! variables. It is 0 for equal samples and at most 2.
//!
//! - [`Sample`] holds the results: one value per replicate, time and variable.
//! - [`ecf`] holds the ECF, its domain and the error of two ECFs.
//! - [`reproducibility`] is the test for reproducibility: the distribution of the EFECT
//!   error of random halves of one sample.
//! - [`EfectReport`] is the standard report a modeler publishes with a model.
//! - [`modeler`] grows a sample until it is reproducible and writes the report.
//! - [`curator`] tests whether an independent sample reproduces a report.
//!
//! The crate does no simulation and no file access: it works on numbers, whatever produced
//! them. The numbers follow the reference implementation `libSSR` of the publication.

mod csv;
pub mod curator;
pub mod ecf;
pub mod edf;
mod error;
pub mod fit;
pub mod joint;
pub mod ks;
pub mod modeler;
pub mod report;
pub mod reproducibility;
pub mod rng;
pub mod sample;

pub use curator::{Comparison, CuratorOptions, Distance, compare, p_value};
pub use ecf::EcfOptions;
pub use edf::Edf;
pub use error::Error;
pub use joint::{JointComparison, JointOptions, JointReport, Projector};
pub use ks::{KsComparison, KsOptions, KsReport};
pub use modeler::{Modeler, ModelerOptions, ModelerOutcome, Schedule, SizeTest, Source};
pub use report::{EfectReport, Report};
pub use reproducibility::{ErrorSample, Sampler, SamplingOptions};
pub use sample::Sample;

/// The EFECT level of the reports of this crate.
pub const EFECT_LEVEL: u32 = 0;

/// The EFECT version of the reports of this crate.
pub const EFECT_VERSION: u32 = 0;

/// The value of `map` for every item, in the order of the items: on every core with the
/// feature `parallel`. The items are the cells of a sample, which are independent, so the
/// values do not depend on the threads.
pub(crate) fn map_cells<I: Sync, T: Send>(
    items: &[I],
    map: impl Fn(&I) -> T + Sync + Send,
) -> Vec<T> {
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        items.par_iter().map(map).collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        items.iter().map(map).collect()
    }
}

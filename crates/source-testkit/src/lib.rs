//! Test support for source adapters: the contract suite every adapter must
//! pass, a generic reference adapter and the rules for fixtures.
//!
//! Only ever a dev-dependency. Nothing here accesses the network.

pub mod contract;
mod dummy;
pub mod fixtures;

pub use dummy::DummyAdapter;

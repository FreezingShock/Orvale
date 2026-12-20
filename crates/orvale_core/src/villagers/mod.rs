//! Villagers (15 Dec 2026): the people of the spawn village. Each one may claim one job block in the world, and no
//! other villager can hold it while they do. The job set follows the shape of a classic block-bound profession list
//! (one workstation per trade), with Orvale's own trades, names, clothes and block models.
//!
//! - [`jobs`]: the trades and which block each one works at.
//! - [`look`]: the fine-voxel figures (one rig per trade and face).
//! - [`stations`]: the models of the job blocks that are new with villagers.
//!
//! No trading yet. Villagers are meant to host Hearth Orders and the coin economy later: the hooks are
//! [`jobs::Job::order_board`] and the `HOOK` notes in `jobs`.
pub mod anim;
pub mod bond;
pub mod dialogue;
pub mod garden;
pub mod jobs;
pub mod keeper;
pub mod look;
pub mod path;
pub mod sim;
pub mod sites;
pub mod stations;
pub mod talk;
pub mod trade;

pub use jobs::Job;

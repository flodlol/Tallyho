//! tallyho-core: collects token usage from local AI CLI logs, stores it in SQLite,
//! prices it at API rates, fetches live plan limits and produces snapshots for
//! the tray, dashboard and OS widgets.

pub mod aggregate;
pub mod collectors;
pub mod config;
pub mod db;
pub mod engine;
pub mod lan;
pub mod limits;
pub mod model;
pub mod notify;
pub mod paths;
pub mod pricing;
pub mod project;
pub mod providers;
pub mod snapshot;
pub mod sync;

pub use engine::Engine;

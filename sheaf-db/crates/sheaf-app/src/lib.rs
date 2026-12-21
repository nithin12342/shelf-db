// sheaf-app library surface - Topological Query Language only.
//
// The database speaks one query language, the Topological Query Language
// (TQL). The hypercell executor lives in `topological`. There is no SQL
// frontend, no PostgreSQL wire server, and no relational row store.

pub mod checklist;
pub mod engine_bridge;
pub mod exec;
pub mod model;
pub mod service;
pub mod topological;
pub mod tql_eval;

#[cfg(feature = "flight")]
pub mod flight;

pub use model::{QueryOutput, Result};

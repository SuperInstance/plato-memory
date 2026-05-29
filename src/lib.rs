//! # plato-memory
//!
//! Agent memory system for Plato Shell — persistence, recall, consolidation,
//! working memory, and episodic chaining.

mod episodic;
mod memory;
mod query;
mod store;
mod working;

pub use episodic::{Event, EpisodicMemory};
pub use memory::{Memory, MemoryId, MemoryType};
pub use query::RecallQuery;
pub use store::MemoryStore;
pub use working::WorkingMemory;

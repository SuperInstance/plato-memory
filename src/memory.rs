use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type MemoryId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryType {
    Episodic,
    Semantic,
    Procedural,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: MemoryId,
    pub topic: String,
    pub content: String,
    pub importance: f64,
    pub timestamp: u64,
    pub tags: Vec<String>,
    pub source: String,
    pub memory_type: MemoryType,
}

impl Memory {
    pub fn new(
        topic: impl Into<String>,
        content: impl Into<String>,
        importance: f64,
        source: impl Into<String>,
        memory_type: MemoryType,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            topic: topic.into(),
            content: content.into(),
            importance: importance.clamp(0.0, 1.0),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            tags: Vec::new(),
            source: source.into(),
            memory_type,
        }
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_timestamp(mut self, ts: u64) -> Self {
        self.timestamp = ts;
        self
    }
}

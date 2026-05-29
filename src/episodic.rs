use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub content: String,
    pub cause: Option<String>,
}

/// Episodic memory: chronological sequence of events with causal links.
pub struct EpisodicMemory {
    events: Vec<Event>,
}

impl EpisodicMemory {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Add an event, optionally linked to a cause.
    pub fn add_event(&mut self, event: &str, cause: Option<&str>) {
        self.events.push(Event {
            content: event.to_string(),
            cause: cause.map(|c| c.to_string()),
        });
    }

    /// Get the full chain of events in order.
    pub fn chain(&self) -> Vec<Event> {
        self.events.clone()
    }

    /// Find the cause of a given event content.
    pub fn cause_of(&self, event: &str) -> Option<String> {
        self.events
            .iter()
            .find(|e| e.content == event)
            .and_then(|e| e.cause.clone())
    }
}

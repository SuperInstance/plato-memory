use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecallQuery {
    pub topic: Option<String>,
    pub since: Option<u64>,
    pub min_importance: Option<f64>,
    pub tags: Vec<String>,
    pub limit: Option<usize>,
}

impl RecallQuery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn topic(mut self, topic: impl Into<String>) -> Self {
        self.topic = Some(topic.into());
        self
    }

    pub fn since(mut self, ts: u64) -> Self {
        self.since = Some(ts);
        self
    }

    pub fn min_importance(mut self, imp: f64) -> Self {
        self.min_importance = Some(imp);
        self
    }

    pub fn tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }
}

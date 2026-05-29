use crate::{Memory, MemoryId, MemoryType, RecallQuery};
use std::collections::HashMap;

/// Long-term memory store with indexing, recall, and consolidation.
pub struct MemoryStore {
    memories: HashMap<MemoryId, Memory>,
    topic_index: HashMap<String, Vec<MemoryId>>,
    tag_index: HashMap<String, Vec<MemoryId>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            memories: HashMap::new(),
            topic_index: HashMap::new(),
            tag_index: HashMap::new(),
        }
    }

    /// Store a memory and return its ID.
    pub fn store(&mut self, memory: Memory) -> MemoryId {
        let id = memory.id.clone();
        let topic = memory.topic.clone();
        let tags = memory.tags.clone();

        // Index by topic
        self.topic_index
            .entry(topic)
            .or_default()
            .push(id.clone());

        // Index by tags
        for tag in &tags {
            self.tag_index
                .entry(tag.clone())
                .or_default()
                .push(id.clone());
        }

        self.memories.insert(id.clone(), memory);
        id
    }

    /// Recall memories matching the query.
    pub fn recall(&self, query: &RecallQuery) -> Vec<Memory> {
        let mut results: Vec<Memory> = self
            .memories
            .values()
            .filter(|m| {
                // Topic filter
                if let Some(ref topic) = query.topic {
                    if m.topic != *topic {
                        return false;
                    }
                }
                // Time filter
                if let Some(since) = query.since {
                    if m.timestamp < since {
                        return false;
                    }
                }
                // Importance filter
                if let Some(min_imp) = query.min_importance {
                    if m.importance < min_imp {
                        return false;
                    }
                }
                // Tags filter (all query tags must be present)
                if !query.tags.is_empty() {
                    for tag in &query.tags {
                        if !m.tags.contains(tag) {
                            return false;
                        }
                    }
                }
                true
            })
            .cloned()
            .collect();

        // Sort by timestamp descending (newest first)
        results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // Apply limit
        if let Some(limit) = query.limit {
            results.truncate(limit);
        }

        results
    }

    /// Consolidate memories older than `older_than_ms` into compressed summaries.
    /// Returns the summary memories created. Original memories are removed.
    pub fn consolidate(&mut self, older_than_ms: u64) -> Vec<Memory> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let cutoff = now.saturating_sub(older_than_ms);

        // Group old memories by topic
        let mut groups: HashMap<String, Vec<Memory>> = HashMap::new();
        let mut old_ids: Vec<MemoryId> = Vec::new();

        for (id, mem) in &self.memories {
            if mem.timestamp < cutoff {
                groups
                    .entry(mem.topic.clone())
                    .or_default()
                    .push(mem.clone());
                old_ids.push(id.clone());
            }
        }

        // Remove old memories
        for id in &old_ids {
            self.forget(id.clone());
        }

        // Create summaries
        let mut summaries = Vec::new();
        for (topic, group) in groups {
            if group.is_empty() {
                continue;
            }

            let count = group.len();
            let avg_importance =
                group.iter().map(|m| m.importance).sum::<f64>() / count as f64;

            let all_tags: Vec<String> = group
                .iter()
                .flat_map(|m| m.tags.clone())
                .collect::<std::collections::HashSet<_>>()
                .into_iter()
                .collect();

            let contents: Vec<&str> = group.iter().map(|m| m.content.as_str()).collect();
            let summary_content = format!(
                "[Consolidated {} memories] {}",
                count,
                contents.join("; ")
            );

            let earliest_ts = group.iter().map(|m| m.timestamp).min().unwrap_or(0);

            let summary = Memory {
                id: uuid::Uuid::new_v4().to_string(),
                topic: topic,
                content: summary_content,
                importance: avg_importance,
                timestamp: earliest_ts,
                tags: all_tags,
                source: "system".to_string(),
                memory_type: MemoryType::Semantic,
            };

            let id = summary.id.clone();
            self.memories.insert(id.clone(), summary.clone());
            self.topic_index
                .entry(summary.topic.clone())
                .or_default()
                .push(id);
            for tag in &summary.tags {
                self.tag_index
                    .entry(tag.clone())
                    .or_default()
                    .push(summary.id.clone());
            }

            summaries.push(summary);
        }

        summaries
    }

    /// Remove a memory by ID.
    pub fn forget(&mut self, memory_id: MemoryId) {
        if let Some(mem) = self.memories.remove(&memory_id) {
            // Remove from topic index
            if let Some(ids) = self.topic_index.get_mut(&mem.topic) {
                ids.retain(|id| id != &memory_id);
            }
            // Remove from tag index
            for tag in &mem.tags {
                if let Some(ids) = self.tag_index.get_mut(tag) {
                    ids.retain(|id| id != &memory_id);
                }
            }
        }
    }

    /// Get the N most recent memories.
    pub fn recent(&self, count: usize) -> Vec<Memory> {
        let mut all: Vec<Memory> = self.memories.values().cloned().collect();
        all.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        all.truncate(count);
        all
    }

    /// Get all memories for a topic.
    pub fn by_topic(&self, topic: &str) -> Vec<Memory> {
        self.topic_index
            .get(topic)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.memories.get(id))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }
}

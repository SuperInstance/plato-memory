use std::collections::VecDeque;

const DEFAULT_CAPACITY: usize = 100;

/// Short-term working memory with fixed capacity and LRU eviction.
pub struct WorkingMemory {
    buffer: VecDeque<String>,
    capacity: usize,
}

impl WorkingMemory {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Push an item. Evicts the oldest if at capacity.
    pub fn push(&mut self, item: &str) {
        if self.buffer.len() >= self.capacity {
            self.buffer.pop_front();
        }
        self.buffer.push_back(item.to_string());
    }

    /// Pop the most recent item.
    pub fn pop(&mut self) -> Option<String> {
        self.buffer.pop_back()
    }

    /// Get current contents (oldest first).
    pub fn current(&self) -> Vec<String> {
        self.buffer.iter().cloned().collect()
    }

    /// Clear all items.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

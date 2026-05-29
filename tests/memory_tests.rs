use plato_memory::*;

// Helper: create a memory with a fixed timestamp for deterministic tests
fn test_memory(topic: &str, content: &str, importance: f64, ts: u64) -> Memory {
    Memory::new(topic, content, importance, "agent", MemoryType::Semantic)
        .with_timestamp(ts)
        .with_tags(vec!["test".to_string()])
}

#[test]
fn store_and_recall_a_memory() {
    let mut store = MemoryStore::new();
    let mem = Memory::new("rust", "Learned about traits", 0.8, "agent", MemoryType::Semantic);
    let id = store.store(mem.clone());

    let results = store.recall(&RecallQuery::new().topic("rust"));
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].id, id);
    assert_eq!(results[0].content, "Learned about traits");
}

#[test]
fn recall_by_topic() {
    let mut store = MemoryStore::new();
    store.store(test_memory("rust", "traits", 0.7, 1000));
    store.store(test_memory("rust", "lifetimes", 0.8, 2000));
    store.store(test_memory("python", "decorators", 0.5, 3000));

    let results = store.recall(&RecallQuery::new().topic("rust"));
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|m| m.topic == "rust"));
}

#[test]
fn recall_by_time_range() {
    let mut store = MemoryStore::new();
    store.store(test_memory("a", "old", 0.5, 1000));
    store.store(test_memory("a", "mid", 0.5, 5000));
    store.store(test_memory("a", "new", 0.5, 9000));

    let results = store.recall(&RecallQuery::new().since(4000));
    assert_eq!(results.len(), 2);
}

#[test]
fn recall_by_importance_threshold() {
    let mut store = MemoryStore::new();
    store.store(test_memory("a", "low", 0.2, 1000));
    store.store(test_memory("a", "mid", 0.5, 2000));
    store.store(test_memory("a", "high", 0.9, 3000));

    let results = store.recall(&RecallQuery::new().min_importance(0.4));
    assert_eq!(results.len(), 2);
}

#[test]
fn recall_by_tags() {
    let mut store = MemoryStore::new();
    let m1 = Memory::new("a", "tagged", 0.5, "agent", MemoryType::Semantic)
        .with_tags(vec!["rust".to_string(), "systems".to_string()]);
    let m2 = Memory::new("a", "untagged", 0.5, "agent", MemoryType::Semantic)
        .with_tags(vec!["python".to_string()]);
    store.store(m1);
    store.store(m2);

    let results = store.recall(&RecallQuery::new().tags(vec!["rust".to_string()]));
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].content, "tagged");
}

#[test]
fn consolidation_compresses_old_memories() {
    let mut store = MemoryStore::new();
    // Use timestamps far in the past
    store.store(test_memory("topic1", "alpha", 0.6, 100));
    store.store(test_memory("topic1", "beta", 0.7, 200));
    store.store(test_memory("topic2", "gamma", 0.8, 300));

    let summaries = store.consolidate(1000); // anything older than 1s ago
    assert!(!summaries.is_empty());
    assert!(summaries.iter().all(|s| s.content.starts_with("[Consolidated")));
    // All remaining memories should be summaries (consolidated)
    let remaining = store.recent(100);
    assert!(remaining.iter().all(|m| m.content.contains("[Consolidated")));
    assert!(remaining.iter().all(|m| m.memory_type == MemoryType::Semantic));
}

#[test]
fn consolidation_produces_summaries() {
    let mut store = MemoryStore::new();
    store.store(test_memory("ai", "neural nets", 0.5, 100));
    store.store(test_memory("ai", "transformers", 0.9, 200));

    let summaries = store.consolidate(1000);
    let ai_summary = summaries.iter().find(|s| s.topic == "ai").unwrap();
    assert!(ai_summary.content.contains("neural nets"));
    assert!(ai_summary.content.contains("transformers"));
    assert_eq!(ai_summary.memory_type, MemoryType::Semantic);
}

#[test]
fn working_memory_push_pop() {
    let mut wm = WorkingMemory::new();
    wm.push("first");
    wm.push("second");
    assert_eq!(wm.pop(), Some("second".to_string()));
    assert_eq!(wm.pop(), Some("first".to_string()));
    assert_eq!(wm.pop(), None);
}

#[test]
fn working_memory_lru_eviction() {
    let mut wm = WorkingMemory::with_capacity(3);
    wm.push("a");
    wm.push("b");
    wm.push("c");
    wm.push("d"); // should evict "a"
    let items = wm.current();
    assert_eq!(items, vec!["b", "c", "d"]);
}

#[test]
fn episodic_chain_of_events() {
    let mut ep = EpisodicMemory::new();
    ep.add_event("user asked question", None);
    ep.add_event("agent researched", Some("user asked question".to_string().leak() as &str));
    ep.add_event("agent replied", Some("agent researched"));

    let chain = ep.chain();
    assert_eq!(chain.len(), 3);
    assert_eq!(chain[0].content, "user asked question");
    assert_eq!(chain[2].content, "agent replied");
}

#[test]
fn episodic_cause_tracking() {
    let mut ep = EpisodicMemory::new();
    ep.add_event("root", None);
    ep.add_event("consequence", Some("root"));

    assert_eq!(ep.cause_of("consequence"), Some("root".to_string()));
    assert_eq!(ep.cause_of("root"), None);
    assert_eq!(ep.cause_of("nonexistent"), None);
}

#[test]
fn forget_removes_memory() {
    let mut store = MemoryStore::new();
    let id = store.store(test_memory("x", "forget me", 0.5, 1000));
    assert_eq!(store.recent(10).len(), 1);

    store.forget(id);
    assert!(store.recent(10).is_empty());
    assert!(store.by_topic("x").is_empty());
}

#[test]
fn recent_returns_most_recent() {
    let mut store = MemoryStore::new();
    store.store(test_memory("a", "old", 0.5, 1000));
    store.store(test_memory("a", "newer", 0.5, 3000));
    store.store(test_memory("a", "newest", 0.5, 5000));

    let recent = store.recent(2);
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0].content, "newest");
    assert_eq!(recent[1].content, "newer");
}

#[test]
fn by_topic_returns_matching() {
    let mut store = MemoryStore::new();
    store.store(test_memory("rust", "item1", 0.5, 1000));
    store.store(test_memory("python", "item2", 0.5, 2000));

    let rust = store.by_topic("rust");
    assert_eq!(rust.len(), 1);
    assert_eq!(rust[0].content, "item1");
    assert!(store.by_topic("go").is_empty());
}

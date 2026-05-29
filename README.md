# plato-memory — The Agent Hippocampus

Three-tier memory system for Plato agents: episodic (event chains), semantic (topic-indexed long-term storage), and working (fixed-capacity short-term buffer with LRU eviction).

**Part of the [Plato](https://github.com/SuperInstance/plato-shell) ecosystem.**

## What This Gives You

- **MemoryStore** — long-term storage with topic and tag indexing, time filtering, importance ranking
- **WorkingMemory** — fixed-capacity LRU buffer for recent context
- **EpisodicMemory** — chronological event chains with causal links
- **RecallQuery** — filter by topic, tags, importance, time, with result limits
- **Three memory types** — Episodic, Semantic, Procedural

## Quick Start

```rust
use plato_memory::*;

// Long-term store
let mut store = MemoryStore::new();
let id = store.store(Memory::new("math", "Fourier transform decomposes signals", 0.9, "plato-room", MemoryType::Semantic));

// Recall with filters
let results = store.recall(
    RecallQuery::new()
        .topic("math")
        .min_importance(0.8)
        .limit(10)
);

// Working memory (short-term buffer)
let mut working = WorkingMemory::with_capacity(50);
working.push("current task: analyze dataset");
working.push("found anomaly at index 42");
let context = working.current();

// Episodic memory (causal chains)
let mut episodes = EpisodicMemory::new();
episodes.add_event("started analysis", None);
episodes.add_event("detected outlier", Some("started analysis"));
let why = episodes.cause_of("detected outlier"); // "started analysis"
```

## How It Fits

Agents need memory that works like human memory. Episodic for what happened, semantic for what's known, working for what's current. Used by [plato-session](https://github.com/SuperInstance/plato-session) for session persistence and [plato-shell](https://github.com/SuperInstance/plato-shell) for agent context management.

## Installation

```toml
[dependencies]
plato-memory = "0.1"
```

## Testing

```bash
cargo test
```

## License

MIT

modules! {
    "backend.freshness_window@0.1.0" => "freshness_window.rs" {
        binding: stringify!(use app_components::freshness_window::freshness_window;),
        interface: "freshness_window(stored_at, now, fresh_ticks, stale_ticks) -> Option<Freshness>",
        name: "Fresh and stale cache window",
        purpose: "Classify cached data within separate fresh and stale-serving lifetimes.",
        assumption: "Monotonic ticks from one clock; fresh and stale durations use same unit.",
        example: "Serve stale data only during its explicitly permitted grace period.",
        requires: &[],
        aliases: &["stale while revalidate", "cache freshness"],
    }
    "backend.cache_fill_gate@0.1.0" => "cache_fill_gate.rs" {
        binding: stringify!(use app_components::cache_fill_gate::CacheFillGate;),
        interface: "CacheFillGate<K>::new(), begin(key), finish(&key, generation), invalidate(&key)",
        name: "Generation-fenced cache fills",
        purpose: "Deduplicate in-flight refreshes and reject completion after invalidation.",
        assumption: "Single owner. At most one current fill per key represented by a globally unique generation within this gate.",
        example: "Only commit a cache fill when its generation is still current.",
        requires: &[],
        aliases: &["single flight", "stale cache fill prevention"],
    }
    "backend.refresh_cache@0.1.0" => "refresh_cache.rs" {
        binding: stringify!(use app_components::refresh_cache::RefreshCache;),
        interface: "RefreshCache<K,V>::new(fresh_ticks, stale_ticks), lookup(&key, now), begin(key), complete(&key, generation, value, now), invalidate(&key)",
        name: "Generation-fenced stale-serving cache",
        purpose: "Serve cached values by freshness and coordinate refreshes so invalidation blocks obsolete results.",
        assumption: "Single mutable owner, common clock ticks, caller bounds entry count and handles refresh failures.",
        example: "Use stale results during refresh, then atomically replace or invalidate.",
        requires: &["backend.freshness_window@0.1.0", "backend.cache_fill_gate@0.1.0"],
        aliases: &["stale cache", "refresh deduplication", "background cache update"],
    }
    "backend.cache_tag_index@0.1.0" => "cache_tag_index.rs" {
        binding: stringify!(use app_components::cache_tag_index::CacheTagIndex;),
        interface: "CacheTagIndex<K,T>::new(), bind(key,tags), remove(&key), invalidate(&tag) -> Vec<K>",
        name: "Tag-based cache invalidation",
        purpose: "Associate cache keys with dependency tags and remove matching keys when a changed tag is invalidated.",
        assumption: "Single owner; caller synchronously removes returned keys from its cache.",
        example: "Invalidate all cached views of a changed record or collection.",
        requires: &[],
        aliases: &["dependency invalidation", "cache tags"],
    }
    "backend.writeback_tracker@0.1.0" => "writeback_tracker.rs" {
        binding: stringify!(use app_components::writeback_tracker::WritebackTracker;),
        interface: "WritebackTracker<K>::new(), mark(key, revision), pending(), acknowledge(&key, revision)",
        name: "Revision-aware writeback tracking",
        purpose: "Keep dirty keys until their exact revision has been persisted; superseded flush acknowledgements cannot clear later changes.",
        assumption: "Caller uses strictly increasing key revisions and orders durable writes by revision. Exclusive mutable access.",
        example: "Batch dirty records for persistence without losing intervening edits.",
        requires: &[],
        aliases: &["dirty cache", "writeback acknowledgement"],
    }
    "backend.cache_admission_history@0.1.0" => "cache_admission_history.rs" {
        binding: stringify!(use app_components::cache_admission_history::CacheAdmissionHistory;),
        interface: "CacheAdmissionHistory<K>::new(NonZeroUsize), observe(key) -> bool",
        name: "Two-hit cache admission history",
        purpose: "Require a repeated reference before admitting a key and cap the retained observation history.",
        assumption: "Exclusive owner; FIFO observation history; admissions remain caller controlled.",
        example: "Avoid filling a cache with one-time scans.",
        requires: &[],
        aliases: &["two hit admission", "cache pollution prevention"],
    }
    "backend.weighted_eviction@0.1.0" => "weighted_eviction.rs" {
        binding: stringify!(use app_components::weighted_eviction::weighted_eviction;),
        interface: "weighted_eviction(weights: &[NonZeroU64], incoming: NonZeroU64, capacity: NonZeroU64) -> Option<usize>",
        name: "Weighted FIFO cache eviction planning",
        purpose: "Find the minimum leading entries to evict before a new value fits a measured capacity budget.",
        assumption: "Entries are ordered oldest first. Units are caller-defined positive weights and capacity is positive.",
        example: "Determine required FIFO eviction count for a large cached response.",
        requires: &[],
        aliases: &["size bounded cache", "weighted eviction"],
    }
    "backend.negative_cache@0.1.0" => "negative_cache.rs" {
        binding: stringify!(use app_components::negative_cache::NegativeCache;),
        interface: "NegativeCache<K>::new(capacity,lifetime), record_missing(key,now), is_missing(&key,now), invalidate(&key)",
        name: "Bounded negative lookup cache",
        purpose: "Temporarily suppress repeated missing-key lookups while allowing explicit invalidation and bounded eviction.",
        assumption: "Only confirmed absence may be cached. Caller chooses a monotonic timestamp and positive lifetime. FIFO eviction.",
        example: "Clear the negative marker when a record is created.",
        requires: &[],
        aliases: &["cache missing records", "negative lookup", "absence cache"],
    }
    "backend.weighted_fifo_cache@0.1.0" => "weighted_fifo_cache.rs" {
        binding: stringify!(use app_components::weighted_fifo_cache::WeightedFifoCache;),
        interface: "WeightedFifoCache<K,V>::new(capacity), insert(key,value,weight), get(&key)",
        name: "Measured-weight FIFO cache",
        purpose: "Evict the oldest entries as necessary to enforce a total measured-weight budget, preserving state on oversized writes.",
        assumption: "Exclusive access; caller supplies positive weights in common unit. FIFO by successful insertion and replacement; reads do not adjust order.",
        example: "Retain weighted cached responses under an explicit memory or item cost estimate.",
        requires: &["backend.weighted_eviction@0.1.0"],
        aliases: &["weighted cache", "FIFO size eviction"],
    }
    "backend.read_through_cache@0.1.0" => "read_through_cache.rs" {
        binding: stringify!(use app_components::read_through_cache::ReadThroughCache;),
        interface: "ReadThroughCache::new(capacity), get_or_load(&key, load) -> Result<V, E>, get(&key) -> Option<V>, insert(key, value)",
        name: "Read-through LRU cache",
        purpose: "Load missing values once through a caller loader and cache successes in an LRU cache.",
        assumption: "Loader errors are never cached. Hits return a clone without invoking the loader.",
        example: "Cache rendered pages and load each at most once.",
        requires: &["backend.lru_cache@0.1.0"],
        aliases: &["read-through cache", "cache loader", "load on miss"],
    }
    "backend.expiry_jitter@0.1.0" => "expiry_jitter.rs" {
        binding: stringify!(use app_components::expiry_jitter::JitteredTtl;),
        interface: "JitteredTtl::new(ttl_ticks, max_jitter_ticks), expiry_tick(now_tick, random) -> u64",
        name: "Jittered expiry ticks",
        purpose: "Shorten each expiry by a caller-random amount so many entries do not expire together.",
        assumption: "Jitter is below the time to live, so expiry is always in the future. The caller supplies randomness.",
        example: "Spread cache expiries to avoid a refresh stampede.",
        requires: &[],
        aliases: &["expiry jitter", "ttl jitter", "stampede spread"],
    }
    "backend.frequency_admission@0.1.0" => "frequency_admission.rs" {
        binding: stringify!(use app_components::frequency_admission::FrequencySketch;),
        interface: "FrequencySketch::new(counter_count, reset_threshold) -> Result<Self, SketchConfigError>, record(hash), estimate(hash) -> u8, should_admit(candidate_hash, victim_hash)",
        name: "Frequency sketch admission",
        purpose: "Estimate key frequency in fixed counters so caches admit hotter candidates over colder victims.",
        assumption: "The caller supplies stable hashes and a positive reservable counter count. Counters halve periodically so old heat decays.",
        example: "Admit a cache entry only when it looks hotter than the eviction victim.",
        requires: &[],
        aliases: &["frequency sketch", "cache admission", "hot key estimate"],
    }
}

modules! {
    "backend.expiring_cache@0.1.0" => "expiring_cache.rs" {
        binding: stringify!(use app_components::expiring_cache::ExpiringCache;),
        interface: "ExpiringCache::new(capacity), insert(key, value, ttl_ticks, now_tick), get(key, now_tick), prune(now_tick)",
        name: "Bounded cache with per-entry expiry",
        purpose: "Expire stale records and evict the oldest live insertion when full.",
        assumption: "Positive capacity and lifetimes. Use one nondecreasing clock with a consistent tick unit. Reads do not reorder live entries.",
        example: "Retain recent responses until their individual deadlines.",
        requires: &[],
        aliases: &[
            "ttl cache",
            "expiring cache",
            "time to live",
            "fifo eviction",
        ],
    }
    "backend.lru_cache@0.1.0" => "lru_cache.rs" {
        binding: stringify!(use app_components::lru_cache::LruCache;),
        interface: "LruCache::new(capacity), get(key), insert(key, value), remove(key)",
        name: "Least recently used cache",
        purpose: "Promote accessed entries and evict the least recently used when capacity is reached.",
        assumption: "Positive capacity. Linear lookup suits small local caches.",
        example: "Keep recently opened documents in memory.",
        requires: &[],
        aliases: &["lru cache", "least recently used", "cache eviction"],
    }
    "backend.clock_cache@0.1.0" => "clock_cache.rs" {
        binding: stringify!(use app_components::clock_cache::ClockCache;),
        interface: "ClockCache::new(capacity) -> Result<Self, ClockCacheConfigError>, get(&key) -> Option<&V>, insert(key, value) -> Option<(K, V)>, contains(&key)",
        name: "CLOCK second-chance cache",
        purpose: "Evict by sweeping a clock hand that clears reference bits before evicting.",
        assumption: "Capacity must be positive and reservable. Reads set the reference bit; contains does not. Replacement never evicts.",
        example: "Cache pages with cheap approximate LRU behaviour.",
        requires: &[],
        aliases: &["clock cache", "second chance eviction", "clock eviction"],
    }
    "backend.segmented_lru@0.1.0" => "segmented_lru.rs" {
        binding: stringify!(use app_components::segmented_lru::SegmentedLru;),
        interface: "SegmentedLru::new(probation_capacity, protected_capacity), get(&key), insert(key, value), segment_of(&key), len()",
        name: "Segmented LRU cache",
        purpose: "Admit new keys to probation and promote them on a second touch so scans cannot evict proven entries.",
        assumption: "Protected overflow demotes its least recent entry to probation. Checking a segment refreshes recency.",
        example: "Cache hot documents while bulk scans churn cold keys.",
        requires: &["backend.lru_cache@0.1.0"],
        aliases: &["segmented lru", "slru cache", "scan resistant cache"],
    }
}

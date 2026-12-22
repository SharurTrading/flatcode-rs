modules! {
    "backend.route_select@0.1.0" => "route_select.rs" {
        binding: stringify!(use app_components::route_select::route_select;),
        interface: "route_select<T:Eq>(topic:&[T],routes:&[Vec<T>]) -> Option<usize>",
        name: "Specific route selection",
        purpose: "Select an exact topic segment prefix, preferring longest matching route.",
        assumption: "Topics and routes are pre-split by caller; empty route is fallback; equally specific matches keep input order.",
        example: "Route a request to its most specific registered handler.",
        requires: &[],
        aliases: &["topic routing", "longest matching prefix"],
    }
    "backend.subscription_routes@0.1.0" => "subscription_routes.rs" {
        binding: stringify!(use app_components::subscription_routes::subscription_routes;),
        interface: "subscription_routes(topic:&[T], subscriptions:&[(Vec<T>,S)]) -> BTreeSet<&S>",
        name: "Deduplicated subscription fanout routing",
        purpose: "Collect distinct subscribers whose segment prefixes match a topic.",
        assumption: "Route prefixes are pre-split; empty prefix subscribes to all; identities have total order.",
        example: "Publish to every subscriber once despite overlapping subscriptions.",
        requires: &[],
        aliases: &["subscription matching", "deduplicated fanout"],
    }
    "backend.fanout_receipts@0.1.0" => "fanout_receipts.rs" {
        binding: stringify!(use app_components::fanout_receipts::FanoutReceipts;),
        interface: "FanoutReceipts<R>::new(recipients), acknowledge(&recipient), pending(), complete()",
        name: "Independent recipient delivery outcomes",
        purpose: "Track outstanding recipients, accept successful delivery exactly once, and retain failed recipients for retry.",
        assumption: "Single message, fixed recipient set, caller verifies corresponding delivery before acknowledgement.",
        example: "Retry only recipients that have not acknowledged delivery.",
        requires: &[],
        aliases: &["fanout acknowledgements", "recipient retry tracking"],
    }
    "backend.routed_delivery@0.1.0" => "routed_delivery.rs" {
        binding: stringify!(use app_components::routed_delivery::RoutedDelivery;),
        interface: "RoutedDelivery<R,V>::new(topic,subscriptions,value), pending(), acknowledge(&recipient), into_delivered()",
        name: "Topic delivery with per-recipient acknowledgement",
        purpose: "Freeze matched recipients at publication time and retain the message until every recipient acknowledges.",
        assumption: "One message per delivery; subscriber identities stable; caller owns retries and actual effects.",
        example: "Retry a partially delivered topic message across the original recipients.",
        requires: &["backend.subscription_routes@0.1.0", "backend.fanout_receipts@0.1.0"],
        aliases: &["reliable fanout", "matched recipient delivery"],
    }
    "backend.delivery_batch_prefix@0.1.0" => "delivery_batch_prefix.rs" {
        binding: stringify!(use app_components::delivery_batch_prefix::delivery_batch_prefix;),
        interface: "delivery_batch_prefix(costs:&[NonZeroU64], count:NonZeroUsize, budget:NonZeroU64) -> Option<usize>",
        name: "Count and weight bounded delivery prefix",
        purpose: "Choose an ordered message prefix satisfying both batch item count and byte budget; surface an oversized head item.",
        assumption: "Positive per-message costs include caller-chosen overhead. Order cannot be skipped.",
        example: "Choose the next send batch while identifying a head message that can never fit.",
        requires: &[],
        aliases: &["byte bounded batch", "message batch sizing"],
    }
    "backend.permanent_delivery_failure@0.1.0" => "permanent_delivery_failure.rs" {
        binding: stringify!(use app_components::permanent_delivery_failure::permanent_delivery_failure;),
        interface: "permanent_delivery_failure(retryable:bool,attempts_remaining:u64,now:u64,delay:u64,deadline:u64) -> DeliveryDecision",
        name: "Delivery retry decision with deadline",
        purpose: "Classify retryable failures by remaining attempt budget and earliest allowed next dispatch relative to deadline.",
        assumption: "Caller has classified transport/application failure, deadline inclusive, times one monotonic clock.",
        example: "Stop retrying permanent failures and attempts that would exceed delivery deadline.",
        requires: &[],
        aliases: &["retry cutoff", "delivery deadline"],
    }
    "backend.delivery_dedup_window@0.1.0" => "delivery_dedup_window.rs" {
        binding: stringify!(use app_components::delivery_dedup_window::DeliveryDedupWindow;),
        interface: "DeliveryDedupWindow<K>::new(capacity,lifetime), record(key,now), contains(&key,now)",
        name: "Bounded time-limited duplicate delivery tracking",
        purpose: "Remember successful message identities for a configured interval and reject new markers at capacity without evicting live ones.",
        assumption: "Caller calls record only after verified delivery. Monotonic ticks and positive lifetime; exclusive owner.",
        example: "Suppress recently completed duplicate deliveries without silently evicting live markers.",
        requires: &[],
        aliases: &["delivery idempotency window", "completed message deduplication"],
    }
    "backend.delivery_receipt_page@0.1.0" => "delivery_receipt_page.rs" {
        binding: stringify!(use app_components::delivery_receipt_page::delivery_receipt_page;),
        interface: "delivery_receipt_page(ids:&[K],receipts:&[K]) -> Option<Vec<&K>>",
        name: "Classify partial batch delivery receipts",
        purpose: "Partition original batch IDs into accepted and pending with validation of remote receipt membership and uniqueness.",
        assumption: "Message and receipt identities are ordered and unique within each input slice.",
        example: "Retry precisely the unacknowledged subset of a batch.",
        requires: &[],
        aliases: &["partial batch acknowledgements", "retry failed batch entries"],
    }
    "backend.retry_batch_plan@0.1.0" => "retry_batch_plan.rs" {
        binding: stringify!(use app_components::retry_batch_plan::retry_batch_plan;),
        interface: "retry_batch_plan(sent,receipts,count,budget) -> Option<Vec<&K>>",
        name: "Partial batch retry planning under send budgets",
        purpose: "Validate receipt membership and preserve failed item order when planning a retry batch under count and byte limits.",
        assumption: "Unique identities in original batch; positive item costs; receipts refer to the same attempted batch.",
        example: "Retry unacknowledged messages in order while respecting transport limits.",
        requires: &["backend.delivery_batch_prefix@0.1.0", "backend.delivery_receipt_page@0.1.0"],
        aliases: &["partial delivery retry", "bounded retransmission"],
    }
    "backend.shard_router@0.1.0" => "shard_router.rs" {
        binding: stringify!(use app_components::shard_router::rendezvous_shard;),
        interface: "shard_for_hash(hash, shard_count) -> Option<usize>, rendezvous_shard(key_hash, shard_hashes) -> Option<usize>",
        name: "Shard routing by hash",
        purpose: "Map keys to shards by remainder or by rendezvous hashing that remaps only a removed shard's keys.",
        assumption: "The caller supplies well-distributed key and shard hashes. Score ties go to the lowest index.",
        example: "Route tenants across partitions with minimal movement on resize.",
        requires: &[],
        aliases: &["shard router", "rendezvous hashing", "hrw hashing", "hash partitioning"],
    }
    "backend.consistent_hash_ring@0.1.0" => "consistent_hash_ring.rs" {
        binding: stringify!(use app_components::consistent_hash_ring::ConsistentHashRing;),
        interface: "ConsistentHashRing::add_node(node, vnode_hashes), remove_node(&node), route(key_hash) -> Option<&K>",
        name: "Consistent hash ring",
        purpose: "Route key hashes to the next virtual node clockwise on a hash ring.",
        assumption: "The caller supplies virtual node hashes. Failed additions change nothing.",
        example: "Spread keys over cache nodes that join and leave.",
        requires: &[],
        aliases: &["consistent hashing", "hash ring", "virtual nodes"],
    }
    "backend.weighted_round_robin@0.1.0" => "weighted_round_robin.rs" {
        binding: stringify!(use app_components::weighted_round_robin::WeightedRoundRobin;),
        interface: "WeightedRoundRobin::add(node, weight), remove(&node), next() -> Option<&K>, total_weight()",
        name: "Smooth weighted round robin",
        purpose: "Pick nodes in smooth proportion to their weights without long runs of one node.",
        assumption: "Weights are positive and fixed per node while registered.",
        example: "Balance traffic 5:1:1 across three backends smoothly.",
        requires: &[],
        aliases: &["weighted round robin", "smooth wrr", "proportional balancing"],
    }
    "backend.canary_router@0.1.0" => "canary_router.rs" {
        binding: stringify!(use app_components::canary_router::CanaryRouter;),
        interface: "CanaryRouter::new(canary_bp), route(key_hash) -> Route, set_canary_bp(bp), canary_for_hash(hash, canary_bp)",
        name: "Sticky canary router",
        purpose: "Route a basis-point share of hashed keys to canary, stickily as the share grows.",
        assumption: "Raising the share only adds canary keys; the same hash always routes the same way at a fixed share.",
        example: "Roll a release out to five percent of tenants stickily.",
        requires: &[],
        aliases: &["canary router", "canary share", "sticky canary"],
    }
}

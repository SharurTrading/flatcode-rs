use super::{
    Attribute, Availability, Completion, Constraint, Package, PackageKind, PackagePin, Variant,
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub pin: &'static str,
    pub name: &'static str,
    pub purpose: &'static str,
    pub interface: &'static str,
    pub assumption: &'static str,
    pub example: &'static str,
    aliases: &'static [&'static str],
}

impl Item {
    pub fn id(&self) -> &'static str {
        self.pin.split_once('@').map_or(self.pin, |(id, _)| id)
    }

    pub fn lookup(query: &str) -> Option<&'static Self> {
        ITEMS
            .iter()
            .find(|item| item.pin == query || item.id() == query)
    }

    pub fn package(&self) -> Package {
        let (id, version) = self.pin.split_once('@').unwrap_or((self.pin, ""));
        let mut facts = vec![
            Constraint::attribute(Attribute::Language, "Rust"),
            Constraint::attribute(Attribute::Capability, self.name),
            Constraint::attribute(Attribute::Interface, self.interface),
            Constraint::attribute(Attribute::Assumption, self.assumption),
            Constraint::attribute(Attribute::Contract, self.purpose),
            Constraint::Completion(Completion::Synchronous),
        ];
        if id.starts_with("ui.egui.") {
            facts.push(Constraint::attribute(Attribute::Framework, "egui"));
        }
        Package {
            pin: PackagePin::new(id, version),
            kind: if id.starts_with("data.") {
                PackageKind::Function
            } else {
                PackageKind::Component
            },
            name: self.name.into(),
            purpose: self.purpose.into(),
            aliases: self.aliases.iter().map(|name| (*name).into()).collect(),
            examples: vec![self.example.into()],
            variants: vec![Variant {
                name: "default".into(),
                availability: Availability::LocalFixture,
                facts,
                required_children: Vec::new(),
                optional_parts: Vec::new(),
                open_slots: Vec::new(),
                required_checks: vec![format!("{}.contract", self.pin)],
            }],
        }
    }
}

pub(crate) static ITEMS: &[Item] = &[
    Item {
        pin: "data.page_count@0.1.0",
        interface: "page_count(item_count, page_size)",
        name: "Total pages including partial",
        purpose: "Count pages needed to show every item, including a final partial page.",
        assumption: "Use a positive page size. For complete groups only use numeric.floor_div.",
        example: "13 items at 6 per page need 3 pages.",
        aliases: &[
            "all pages",
            "include partial page",
            "ceil division",
            "pagination",
            "round up",
        ],
    },
    Item {
        pin: "data.page_range@0.1.0",
        interface: "page_range(item_count, page_index, page_size)",
        name: "Page boundaries",
        purpose: "Select one zero-based page of a slice and clip its last index.",
        assumption: "Positive page size. Pages beyond the input are empty.",
        example: "Show the last three rows of a 23-row table at 10 rows per page.",
        aliases: &[
            "slice pagination",
            "page offset and limit",
            "page of results",
        ],
    },
    Item {
        pin: "data.lower_bound@0.1.0",
        interface: "lower_bound(items, needle)",
        name: "Sorted insertion point",
        purpose: "Find the first position whose value is at least the target.",
        assumption: "Input must already be sorted in ascending order.",
        example: "Locate the first price at or above a threshold.",
        aliases: &[
            "binary search",
            "lower bound",
            "first match",
            "sorted slice",
        ],
    },
    Item {
        pin: "data.equal_range@0.1.0",
        interface: "equal_range(items, needle)",
        name: "All equal values",
        purpose: "Find the range occupied by one key, including duplicates.",
        assumption: "Input must already be sorted in ascending order.",
        example: "Fetch every event with the same timestamp.",
        aliases: &[
            "binary search duplicates",
            "equal range",
            "all matches",
            "sorted slice",
        ],
    },
    Item {
        pin: "data.prefix_range@0.1.0",
        interface: "prefix_range(items, prefix)",
        name: "Sorted prefix lookup",
        purpose: "Find the contiguous range of strings that begin with a prefix.",
        assumption: "Sorted strings in the same case-sensitive order as the lookup.",
        example: "Find names starting with the typed letters.",
        aliases: &[
            "autocomplete",
            "prefix search",
            "starts with",
            "typeahead",
            "sorted text",
        ],
    },
    Item {
        pin: "data.stable_unique@0.1.0",
        interface: "stable_unique(items)",
        name: "Remove duplicates in order",
        purpose: "Keep the first occurrence of each distinct value and preserve input order.",
        assumption: "Equality must consistently identify duplicates.",
        example: "Remove repeated job IDs without changing their order.",
        aliases: &["dedup", "deduplicate", "stable unique", "distinct values"],
    },
    Item {
        pin: "data.group_by_key@0.1.0",
        interface: "group_by_key(items, key)",
        name: "Group by key",
        purpose: "Collect records under a key while preserving input order within each group.",
        assumption: "The caller supplies the grouping key.",
        example: "Group orders by customer.",
        aliases: &["group by", "bucket records", "index by key"],
    },
    Item {
        pin: "data.top_k@0.1.0",
        interface: "top_k(items, k, rank)",
        name: "Highest ranked items",
        purpose: "Select up to k highest ranked values with deterministic ties.",
        assumption: "Use a consistent ordering. Equal ranks keep their input order.",
        example: "Return the top five search suggestions.",
        aliases: &["top k", "largest values", "rank results", "leaderboard"],
    },
    Item {
        pin: "backend.backoff@0.1.0",
        interface: "Backoff::new(initial_ms, max_ms), delay_ms(retry_index)",
        name: "Capped exponential backoff",
        purpose: "Calculate a doubling retry delay in milliseconds up to a configured maximum.",
        assumption: "Zero-based retry index. The caller schedules the wait.",
        example: "Delay a reconnect after a failed attempt.",
        aliases: &["retry delay", "exponential backoff", "reconnect"],
    },
    Item {
        pin: "backend.retry_budget@0.1.0",
        interface: "RetryBudget::new(max_retries, max_elapsed_ms, started_at_ms), reserve_retry(now_ms, delay_ms)",
        name: "Retry budget",
        purpose: "Reserve retries within both an attempt limit and an inclusive elapsed time limit.",
        assumption: "Use one clock in milliseconds. Only reservations count.",
        example: "Stop retrying before a request deadline.",
        aliases: &["retry policy", "limit attempts", "retry deadline"],
    },
    Item {
        pin: "backend.rate_limit@0.1.0",
        interface: "FixedWindowRateLimiter::new(max_requests, window_ms, now_ms), try_acquire(now_ms)",
        name: "Fixed window rate limiter",
        purpose: "Admit requests up to the configured quota in each anchored time window.",
        assumption: "Use a monotonic clock in milliseconds. State belongs to one limiter.",
        example: "Throttle submissions to a per-minute quota.",
        aliases: &[
            "rate limiting",
            "requests per second",
            "throttle",
            "fixed window",
        ],
    },
    Item {
        pin: "backend.debounce@0.1.0",
        interface: "Debouncer::new(quiet_ms), trigger(now_ms), poll(now_ms), cancel()",
        name: "Trailing debounce",
        purpose: "Coalesce events and report readiness after a quiet interval.",
        assumption: "The caller supplies time in milliseconds and polls for readiness.",
        example: "Wait until a user stops typing to search.",
        aliases: &[
            "debounce input",
            "quiet period",
            "coalesce events",
            "delay input",
        ],
    },
    Item {
        pin: "backend.expiry@0.1.0",
        interface: "Expiry::new(created_at_ms, ttl_ms), is_expired(now_ms), remaining_ms(now_ms)",
        name: "Expiry deadline",
        purpose: "Check a time to live and remaining milliseconds against a checked deadline.",
        assumption: "Creation time and clock readings share one timeline.",
        example: "Expire a cached search result after its TTL.",
        aliases: &["ttl", "time to live", "cache expiration", "expiry"],
    },
    Item {
        pin: "backend.revision_gate@0.1.0",
        interface: "RevisionGate::new(revision, snapshot), apply(revision, snapshot)",
        name: "Snapshot revision gate",
        purpose: "Accept a newer snapshot and reject old or repeated revisions.",
        assumption: "Revisions must identify the same stream.",
        example: "Keep late replies from reverting the displayed job state.",
        aliases: &[
            "ignore stale updates",
            "optimistic version",
            "out of order snapshots",
        ],
    },
    Item {
        pin: "backend.progress@0.1.0",
        interface: "Progress::new(total), advance_to(completed)",
        name: "Monotonic progress",
        purpose: "Advance completed units toward a fixed total without regression or overshoot.",
        assumption: "One owner supplies absolute counts, not increments.",
        example: "Reject a progress report that moves a job backwards.",
        aliases: &["progress counter", "completed units", "reject regressions"],
    },
    Item {
        pin: "backend.idempotency@0.1.0",
        interface: "IdempotencyKeys::new(capacity, max_key_bytes), claim(key), forget(key)",
        name: "Bounded idempotency keys",
        purpose: "Detect repeated requests with a capacity and a maximum key length.",
        assumption: "Process-local memory only. Forgetting a key permits reuse.",
        example: "Ignore a duplicate submission while its key is retained.",
        aliases: &[
            "deduplicate requests",
            "duplicate submission",
            "idempotency key",
        ],
    },
    Item {
        pin: "ui.egui.search_field@0.1.0",
        interface: "search_field(ui, id, label, query)",
        name: "Search field",
        purpose: "Edit a search query and clear it from a native egui field.",
        assumption: "The caller owns the query and performs filtering.",
        example: "Filter the job list as text changes.",
        aliases: &["search box", "clear search", "filter input", "text field"],
    },
    Item {
        pin: "ui.egui.empty_state@0.1.0",
        interface: "empty_state(ui, heading, detail, action_label)",
        name: "Empty state",
        purpose: "Show an empty list message and a next action.",
        assumption: "The caller decides when a list is empty and handles the action.",
        example: "Invite the user to add their first job.",
        aliases: &["no results", "blank slate", "empty list"],
    },
    Item {
        pin: "ui.egui.status_badge@0.1.0",
        interface: "status_badge(ui, label, tone)",
        name: "Status badge",
        purpose: "Pair a short status label with a visual cue.",
        assumption: "Use text that conveys the state without relying on colour.",
        example: "Distinguish queued, running and failed jobs.",
        aliases: &["status pill", "state label", "status indicator"],
    },
    Item {
        pin: "ui.egui.progress_track@0.1.0",
        interface: "progress_track(ui, label, percent)",
        name: "Progress track",
        purpose: "Display progress in a compact egui control.",
        assumption: "The caller supplies progress. Rendering does not update job state.",
        example: "Show progress beside each row in a queue.",
        aliases: &["progress bar", "percentage complete", "job progress"],
    },
    Item {
        pin: "ui.egui.filter_tabs@0.1.0",
        interface: "filter_tabs(ui, labels, selected)",
        name: "Filter tabs",
        purpose: "Switch between labelled filters while keeping selection in caller state.",
        assumption: "Provide a stable set of choices and handle filtering outside the widget.",
        example: "Switch between active and completed jobs.",
        aliases: &["segmented control", "tab bar", "filter buttons"],
    },
];

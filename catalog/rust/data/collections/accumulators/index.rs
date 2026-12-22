modules! {
    "data.minimum_queue@0.1.0" => "minimum_queue.rs" {
        binding: stringify!(use app_components::minimum_queue::MinimumQueue;),
        interface: "MinimumQueue<T:Ord>::default(), push(value), pop()->Option<T>, minimum()->Option<&T>, len()->usize, is_empty()->bool",
        name: "FIFO queue with a running minimum",
        purpose: "Maintain a FIFO queue with an inexpensive minimum query.",
        assumption: "Values are stored once; two stacks cache minimum positions; each queued value is moved at most once between stacks.",
        example: "pending.minimum()",
        requires: &[],
        aliases: &["minimum FIFO", "sliding minimum queue"],
    }
    "data.online_lower_median@0.1.0" => "online_lower_median.rs" {
        binding: stringify!(use app_components::online_lower_median::OnlineLowerMedian;),
        interface: "OnlineLowerMedian<T>::default(), insert(value), median()->Option<&T>, len()->usize, is_empty()->bool",
        name: "Running lower median",
        purpose: "Maintain a lower median for an incrementally growing sequence.",
        assumption: "Stores all inserted values in two heaps; even counts use the lower middle value.",
        example: "latencies.median()",
        requires: &[],
        aliases: &["streaming median", "two heap median"],
    }
    "data.range_minimum_index@0.1.0" => "range_minimum_index.rs" {
        binding: stringify!(use app_components::range_minimum_index::RangeMinimumIndex;),
        interface: "RangeMinimumIndex::new(values,max_cells)->Result<Self,RangeIndexError>, minimum(start,end)->Option<&T>",
        name: "Range minimum lookup",
        purpose: "Precompute an immutable sparse table for constant-time minimum queries over contiguous ranges.",
        assumption: "Source values stay borrowed; ranges are nonempty half-open intervals; equal minima select earliest position.",
        example: "RangeMinimumIndex::new(&samples, max_cells)",
        requires: &[],
        aliases: &["sparse table", "range minimum query"],
    }
    "data.stream_top_values@0.1.0" => "stream_top_values.rs" {
        binding: stringify!(use app_components::stream_top_values::StreamTopValues;),
        interface: "StreamTopValues<T:Ord>::new(limit), insert(value), into_descending()->Vec<T>",
        name: "Largest values in a stream",
        purpose: "Retain the largest values seen in a stream with a fixed memory bound.",
        assumption: "Equal values count separately; zero limit retains no values.",
        example: "StreamTopValues::new(limit)",
        requires: &[],
        aliases: &["bounded top k", "streaming top k"],
    }
    "data.fenwick_sums@0.1.0" => "fenwick_sums.rs" {
        binding: stringify!(use app_components::fenwick_sums::FenwickSums;),
        interface: "FenwickSums::new(length), add(index,delta)->Result<(),SumError>, prefix(end)->Result<i128,SumError>, range(start,end)->Result<i128,SumError>",
        name: "Fenwick sums",
        purpose: "Maintain mutable signed values with logarithmic prefix and range sums.",
        assumption: "Indexes are zero-based and end offsets are exclusive. Point values, stored aggregates and returned sums must fit i128; intermediate prefix arithmetic allows exact signed cancellation.",
        example: "FenwickSums::new(length)",
        requires: &[],
        aliases: &["fenwick sums"],
    }
    "data.incremental_group_stats@0.1.0" => "incremental_group_stats.rs" {
        binding: stringify!(use app_components::incremental_group_stats::IncrementalGroupStats;),
        interface: "IncrementalGroupStats<G: Ord + Clone>::default() · replace(id: u64, group: G, value: i64), remove(id), group(&G) -> Option<GroupSummary>, summaries()",
        name: "Retractable group aggregates",
        purpose: "Maintain exact per-group count, i128 sum, min and max across inserts, updates, group moves and deletions.",
        assumption: "Uses a multiplicity map per group so extrema stay exact after deleting duplicates. Empty groups are pruned.",
        example: "stats.replace(1, \"north\", 40)",
        requires: &[],
        aliases: &["online group by", "retractable aggregation", "running min max sum"],
    }
    "data.retractable_histogram@0.1.0" => "retractable_histogram.rs" {
        binding: stringify!(use app_components::retractable_histogram::RetractableHistogram;),
        interface: "RetractableHistogram::new(boundaries) · replace(key, value), remove(&key), snapshot(), quantile_bucket(bps)",
        name: "Keyed retractable histogram",
        purpose: "Maintain exact underflow, middle interval, and overflow counts across keyed updates and removals with nearest-rank quantile bucket queries.",
        assumption: "Boundaries must be nonempty and strictly ascending. Quantiles use basis points in 1..=10_000.",
        example: "RetractableHistogram::new(vec![10, 20, 30])",
        requires: &[],
        aliases: &["retractable histogram", "online quantile bucket", "mutable histogram", "bucket counts"],
    }
    "data.moving_variance_i128@0.1.0" => "moving_variance_i128.rs" {
        binding: stringify!(use app_components::moving_variance_i128::MovingVariance;),
        interface: "MovingVariance::default() · push(i64), retract(i64), count(), sum(), sum_sq(), variance_numerator()",
        name: "Exact integer online variance",
        purpose: "Accumulate exact i128 sum, u128 sum-of-squares, and n * sum_sq - sum^2 variance numerator over i64 values with zero floating-point drift.",
        assumption: "Retracted values must have been previously pushed. Failed checked updates leave state unchanged.",
        example: "MovingVariance::default()",
        requires: &[],
        aliases: &["exact variance", "online variance", "integer sum of squares", "zero drift variance"],
    }
}

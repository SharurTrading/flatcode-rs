modules! {
    "data.zip_exact@0.1.0" => "zip_exact.rs" {
        binding: stringify!(use app_components::zip_exact::ZipExact;),
        interface: "ZipExact::new(left:Iterator,right:Iterator), Iterator<Item=Result<(L::Item,R::Item),ZipMismatch<L::Item,R::Item>>>, into_sources()",
        name: "Zip exact",
        purpose: "Pair iterator items without silently truncating the longer input.",
        assumption: "An unmatched item is returned in a typed error and the adapter terminates; the remaining source iterators can be recovered.",
        example: "ZipExact::new(left, right)",
        requires: &[],
        aliases: &["zip exact"],
    }
    "data.fallible_batches@0.1.0" => "fallible_batches.rs" {
        binding: stringify!(use app_components::fallible_batches::FallibleBatches;),
        interface: "FallibleBatches<I>::new(source,NonZeroUsize), Iterator<Item=Result<Vec<T>,BatchFailure<T,E>>>, into_inner()",
        name: "Fallible batches",
        purpose: "Collect a fallible source iterator into bounded owned batches while preserving partial data on failure.",
        assumption: "Each successful batch is nonempty and no larger than limit; the first source or storage failure stops the adapter and retains already collected values.",
        example: "FallibleBatches::new(source, batch_size)",
        requires: &[],
        aliases: &["fallible batches", "batch iterator"],
    }
    "data.strictly_increasing_iter@0.1.0" => "strictly_increasing_iter.rs" {
        binding: stringify!(use app_components::strictly_increasing_iter::StrictlyIncreasingIter;),
        interface: "StrictlyIncreasingIter<'a,T>::new(values:&'a[T]), Iterator<Item=Result<&'a T,OrderingError>>",
        name: "Strictly increasing iter",
        purpose: "Validate a borrowed sequence lazily as items are consumed, yielding only strictly increasing observations.",
        assumption: "Failed comparison reports the original invalid position and terminates; borrowed inputs remain intact.",
        example: "StrictlyIncreasingIter::new(&values)",
        requires: &[],
        aliases: &["strictly increasing iter"],
    }
    "data.collect_exact_count@0.1.0" => "collect_exact_count.rs" {
        binding: stringify!(use app_components::collect_exact_count::collect_exact_count;),
        interface: "collect_exact_count(source:I,expected,max_count)->Result<Vec<I::Item>,ExactCountError<I>>",
        name: "Collect exact count",
        purpose: "Collect exactly the promised number of iterator items while detecting both short and long input.",
        assumption: "Expected count must fit the caller budget; a long iterator is probed once and the extra owned item plus remaining iterator are returned.",
        example: "collect_exact_count(source, expected, max_count)",
        requires: &[],
        aliases: &["collect exact count"],
    }
    "data.try_fold_recover@0.1.0" => "try_fold_recover.rs" {
        binding: stringify!(use app_components::try_fold_recover::try_fold_recover;),
        interface: "try_fold_recover(initial:A,source:I,step:FnMut(A,I::Item)->Result<A,(A,I::Item,E)>)->Result<A,FoldFailure<A,I,E>>",
        name: "Try fold recover",
        purpose: "Fold owned iterator input while preserving the accumulator, rejected item and unconsumed source on a recoverable step failure.",
        assumption: "Each step consumes its accumulator and item; failure must return both for recovery.",
        example: "try_fold_recover(accumulator, source, step)",
        requires: &[],
        aliases: &["try fold recover"],
    }
}

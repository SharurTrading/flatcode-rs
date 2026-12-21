modules! {
    "data.dirty_region@0.1.0" => "dirty_region.rs" {
        binding: stringify!(use app_components::dirty_region::DirtyRegion;),
        interface: "DirtyRegion::default(), mark(bounds)->Result<(),InvalidRect>, take()->Option<(i32,i32,i32,i32)>",
        name: "Dirty region",
        purpose: "Accumulate the bounding rectangle enclosing all nonempty invalidated regions.",
        assumption: "Rectangles are axis-aligned half-open bounds; zero-area rectangles are ignored and inverted rectangles rejected.",
        example: "DirtyRegion::default()",
        requires: &[],
        aliases: &["dirty region"],
    }
}

modules! {
    "data.orientation_2d@0.1.0" => "orientation_2d.rs" {
        binding: stringify!(use app_components::orientation_2d::orientation_2d;),
        interface: "orientation_2d(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> std::cmp::Ordering",
        name: "Orientation 2D",
        purpose: "Determine the orientation of three integer plane points using a widened determinant.",
        assumption: "Greater means counterclockwise, Less clockwise, Equal collinear.",
        example: "orientation_2d(a, b, c)",
        requires: &[],
        aliases: &["orientation 2d"],
    }
    "data.polygon_twice_signed_area@0.1.0" => "polygon_twice_signed_area.rs" {
        binding: stringify!(use app_components::polygon_twice_signed_area::polygon_twice_signed_area;),
        interface: "polygon_twice_signed_area(vertices: &[(i32, i32)]) -> i128",
        name: "Polygon twice signed area",
        purpose: "Compute twice the signed area of a closed polygon with integer coordinates.",
        assumption: "Closes the last vertex to the first; clockwise traversal produces negative signed area; self-intersection gives algebraic area.",
        example: "polygon_twice_signed_area(&vertices)",
        requires: &[],
        aliases: &["polygon twice signed area"],
    }
    "data.point_on_segment@0.1.0" => "point_on_segment.rs" {
        binding: stringify!(use app_components::point_on_segment::point_on_segment;),
        interface: "point_on_segment(point: (i32, i32), first: (i32, i32), last: (i32, i32)) -> bool",
        name: "Point on segment",
        purpose: "Determine whether an integer point lies on a closed line segment.",
        assumption: "Segment endpoints are inclusive; a zero-length segment matches only its endpoint.",
        example: "point_on_segment(point, first, last)",
        requires: &["data.orientation_2d@0.1.0"],
        aliases: &["point on segment"],
    }
    "data.rect_intersection_area@0.1.0" => "rect_intersection_area.rs" {
        binding: stringify!(use app_components::rect_intersection_area::rect_intersection_area;),
        interface: "rect_intersection_area(left: (i32, i32, i32, i32), right: (i32, i32, i32, i32)) -> Option<u64>",
        name: "Rect intersection area",
        purpose: "Calculate the shared area of two axis-aligned half-open rectangles.",
        assumption: "Each rectangle is `(min_x, min_y, max_x, max_y)`; inverted bounds are invalid.",
        example: "rect_intersection_area(left, right)",
        requires: &[],
        aliases: &["rect intersection area"],
    }
    "data.point_bounding_box@0.1.0" => "point_bounding_box.rs" {
        binding: stringify!(use app_components::point_bounding_box::point_bounding_box;),
        interface: "point_bounding_box(points: &[(i32, i32)]) -> Option<(i32, i32, i32, i32)>",
        name: "Point bounding box",
        purpose: "Find the tightest axis-aligned coordinate bounds containing every point.",
        assumption: "Returns `(min_x, min_y, max_x, max_y)` with inclusive endpoints.",
        example: "point_bounding_box(&points)",
        requires: &[],
        aliases: &["point bounding box"],
    }
    "data.line_segments_intersect@0.1.0" => "line_segments_intersect.rs" {
        binding: stringify!(use app_components::line_segments_intersect::line_segments_intersect;),
        interface: "line_segments_intersect(a: (i32,i32), b: (i32,i32), c: (i32,i32), d: (i32,i32)) -> bool",
        name: "Line segments intersect",
        purpose: "Determine whether two closed line segments have any point in common.",
        assumption: "Exact integer coordinates; endpoint touching and collinear overlap count as intersection.",
        example: "line_segments_intersect(a, b, c, d)",
        requires: &["data.orientation_2d@0.1.0", "data.point_on_segment@0.1.0"],
        aliases: &["line segments intersect"],
    }
    "data.point_polygon_relation@0.1.0" => "point_polygon_relation.rs" {
        binding: stringify!(use app_components::point_polygon_relation::point_polygon_relation;),
        interface: "point_polygon_relation(point:(i32,i32),vertices:&[(i32,i32)])->Option<PolygonRelation>",
        name: "Point polygon relation",
        purpose: "Classify an integer point against a polygon using exact edge and winding tests.",
        assumption: "Polygon is closed implicitly, has at least three vertices and is assumed simple; boundary is reported distinctly.",
        example: "point_polygon_relation(point, &vertices)",
        requires: &["data.orientation_2d@0.1.0", "data.point_on_segment@0.1.0"],
        aliases: &["point polygon relation", "point in polygon"],
    }
    "data.convex_hull_vertices@0.1.0" => "convex_hull_vertices.rs" {
        binding: stringify!(use app_components::convex_hull_vertices::convex_hull_vertices;),
        interface: "convex_hull_vertices(points: &[(i32,i32)]) -> Vec<(i32,i32)>",
        name: "Convex hull vertices",
        purpose: "Construct the extreme-vertex convex hull of integer plane points using monotone chains.",
        assumption: "Duplicate and interior collinear points are omitted; result begins at the lexicographically smallest point and travels counterclockwise.",
        example: "convex_hull_vertices(&points)",
        requires: &["data.orientation_2d@0.1.0"],
        aliases: &["convex hull vertices"],
    }
    "data.nearest_plane_point@0.1.0" => "nearest_plane_point.rs" {
        binding: stringify!(use app_components::nearest_plane_point::nearest_plane_point;),
        interface: "nearest_plane_point(query: (i32,i32), points: &[(i32,i32)]) -> Option<usize>",
        name: "Nearest plane point",
        purpose: "Find the point minimizing exact squared Euclidean distance.",
        assumption: "All coordinates use i32 units; equal distances choose the first original point.",
        example: "nearest_plane_point(query, &points)",
        requires: &[],
        aliases: &["nearest plane point"],
    }
    "data.rasterize_integer_line@0.1.0" => "rasterize_integer_line.rs" {
        binding: stringify!(use app_components::rasterize_integer_line::rasterize_integer_line;),
        interface: "rasterize_integer_line(start: (i32,i32), end: (i32,i32), max_points: usize) -> Option<Vec<(i32,i32)>>",
        name: "Rasterize integer line",
        purpose: "Produce connected raster coordinates approximating a line segment with inclusive endpoints.",
        assumption: "Uses integer error accumulation; output point count is bounded by caller.",
        example: "rasterize_integer_line(start, end, max_points)",
        requires: &[],
        aliases: &["rasterize integer line"],
    }
    "data.rectangle_union_area@0.1.0" => "rectangle_union_area.rs" {
        binding: stringify!(use app_components::rectangle_union_area::rectangle_union_area;),
        interface: "rectangle_union_area(rectangles: &[(i32,i32,i32,i32)], max_cells: usize) -> Option<u128>",
        name: "Rectangle union area",
        purpose: "Compute exact area covered by the union of axis-aligned half-open rectangles.",
        assumption: "Rectangles may overlap but must have non-inverted bounds; coordinate grid cell count is bounded.",
        example: "rectangle_union_area(&rectangles, max_cells)",
        requires: &[],
        aliases: &["rectangle union area", "union of rectangles"],
    }
    "data.squared_distance_to_rectangle@0.1.0" => "squared_distance_to_rectangle.rs" {
        binding: stringify!(use app_components::squared_distance_to_rectangle::squared_distance_to_rectangle;),
        interface: "squared_distance_to_rectangle(point:(i32,i32),rectangle:(i32,i32,i32,i32))->Option<u128>",
        name: "Squared distance to rectangle",
        purpose: "Calculate exact squared Euclidean distance from an integer point to an axis-aligned closed rectangle.",
        assumption: "Rectangle bounds are inclusive and may be degenerate; inverted bounds are invalid.",
        example: "squared_distance_to_rectangle(point, rectangle)",
        requires: &[],
        aliases: &["squared distance to rectangle"],
    }
}

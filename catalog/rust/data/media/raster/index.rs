modules! {
    "data.rgba_over_opaque@0.1.0" => "rgba_over_opaque.rs" {
        binding: stringify!(use app_components::rgba_over_opaque::rgba_over_opaque;),
        interface: "rgba_over_opaque(foreground: [u8; 4], background: [u8; 3]) -> [u8; 3]",
        name: "RGBA over opaque",
        purpose: "Composite a straight-alpha RGBA pixel over an opaque RGB pixel using integer rounding.",
        assumption: "Channels are byte-valued in the same color space; no gamma conversion is performed.",
        example: "rgba_over_opaque(foreground, background)",
        requires: &[],
        aliases: &["rgba over opaque"],
    }
    "data.premultiply_rgba@0.1.0" => "premultiply_rgba.rs" {
        binding: stringify!(use app_components::premultiply_rgba::premultiply_rgba;),
        interface: "premultiply_rgba(pixel: [u8; 4]) -> [u8; 4]",
        name: "Premultiply RGBA",
        purpose: "Convert byte-valued straight-alpha colors to premultiplied alpha using nearest integer rounding.",
        assumption: "Alpha is preserved; RGB channels are in their existing color space.",
        example: "premultiply_rgba(pixel)",
        requires: &[],
        aliases: &["premultiply rgba"],
    }
    "data.unpremultiply_rgba@0.1.0" => "unpremultiply_rgba.rs" {
        binding: stringify!(use app_components::unpremultiply_rgba::unpremultiply_rgba;),
        interface: "unpremultiply_rgba(pixel: [u8; 4]) -> Option<[u8; 4]>",
        name: "Unpremultiply RGBA",
        purpose: "Recover approximate straight-alpha color from a validated premultiplied byte pixel.",
        assumption: "RGB channels must not exceed alpha; transparent black maps to transparent black.",
        example: "unpremultiply_rgba(pixel)",
        requires: &[],
        aliases: &["unpremultiply rgba"],
    }
    "data.crop_raster@0.1.0" => "crop_raster.rs" {
        binding: stringify!(use app_components::crop_raster::crop_raster;),
        interface: "crop_raster<T: Copy>(pixels: &[T], width: usize, height: usize, crop: (usize, usize, usize, usize)) -> Option<Vec<T>>",
        name: "Crop raster",
        purpose: "Copy a rectangular crop from a flat row-major raster.",
        assumption: "Crop is (x, y, width, height); both source shape and crop bounds must be valid.",
        example: "crop_raster(&pixels, width, height, crop)",
        requires: &[],
        aliases: &["crop raster"],
    }
    "data.raster_horizontal_flip@0.1.0" => "raster_horizontal_flip.rs" {
        binding: stringify!(use app_components::raster_horizontal_flip::raster_horizontal_flip;),
        interface: "raster_horizontal_flip<T: Copy>(pixels: &[T], width: usize, height: usize) -> Option<Vec<T>>",
        name: "Raster horizontal flip",
        purpose: "Mirror a row-major rectangular raster across its vertical axis.",
        assumption: "Source length must match dimensions exactly.",
        example: "raster_horizontal_flip(&pixels, width, height)",
        requires: &[],
        aliases: &["raster horizontal flip"],
    }
    "data.nearest_neighbor_resample@0.1.0" => "nearest_neighbor_resample.rs" {
        binding: stringify!(use app_components::nearest_neighbor_resample::nearest_neighbor_resample;),
        interface: "nearest_neighbor_resample<T: Copy>(pixels: &[T], source: (usize, usize), destination: (usize, usize), max_pixels: usize) -> Option<Vec<T>>",
        name: "Nearest neighbor resample",
        purpose: "Resample a raster by mapping each destination coordinate to its source cell.",
        assumption: "Both source dimensions must be positive; destination dimensions may be zero; mapping uses floor of scaled coordinates.",
        example: "nearest_neighbor_resample(&pixels, source, destination, max_pixels)",
        requires: &[],
        aliases: &["nearest neighbor resample", "nearest neighbor resize"],
    }
    "data.aspect_fit_dimensions@0.1.0" => "aspect_fit_dimensions.rs" {
        binding: stringify!(use app_components::aspect_fit_dimensions::aspect_fit_dimensions;),
        interface: "aspect_fit_dimensions(source: (u32, u32), bounds: (u32, u32)) -> Option<(u32, u32)>",
        name: "Aspect fit dimensions",
        purpose: "Calculate the largest integral raster dimensions fitting a bounding rectangle while approximating the source aspect ratio.",
        assumption: "Source dimensions must be positive; the scaled dimension is floored, and bounds may be zero.",
        example: "aspect_fit_dimensions(source, bounds)",
        requires: &[],
        aliases: &["aspect fit dimensions"],
    }
    "data.alpha_bounding_box@0.1.0" => "alpha_bounding_box.rs" {
        binding: stringify!(use app_components::alpha_bounding_box::alpha_bounding_box;),
        interface: "alpha_bounding_box(pixels: &[[u8; 4]], width: usize, height: usize) -> Result<Option<(usize, usize, usize, usize)>, InvalidRaster>",
        name: "Alpha bounding box",
        purpose: "Find the half-open bounding rectangle of all nontransparent pixels.",
        assumption: "A malformed shape is an error; absence of visible pixels returns None.",
        example: "alpha_bounding_box(&pixels, width, height)",
        requires: &[],
        aliases: &["alpha bounding box"],
    }
    "data.rgb_luma_bt601@0.1.0" => "rgb_luma_bt601.rs" {
        proof: ("rgb_luma_bt601.verus", "exact rounded luma for every byte-valued RGB triple"),
        binding: stringify!(use app_components::rgb_luma_bt601::rgb_luma_bt601;),
        interface: "rgb_luma_bt601(pixel: [u8; 3]) -> u8",
        name: "RGB luma BT.601",
        purpose: "Compute rounded full-range BT.601-style integer luma from an RGB byte triple.",
        assumption: "Uses weighted gamma-encoded RGB components 299:587:114, yielding one byte.",
        example: "rgb_luma_bt601(pixel)",
        requires: &[],
        aliases: &["rgb luma bt601"],
    }
    "data.rgb_palette_nearest@0.1.0" => "rgb_palette_nearest.rs" {
        binding: stringify!(use app_components::rgb_palette_nearest::rgb_palette_nearest;),
        interface: "rgb_palette_nearest(pixel: [u8; 3], palette: &[[u8; 3]]) -> Option<usize>",
        name: "RGB palette nearest",
        purpose: "Find the palette entry with the smallest squared RGB distance.",
        assumption: "Distance is computed in the given byte color space; earlier palette entry wins ties.",
        example: "rgb_palette_nearest(pixel, &palette)",
        requires: &[],
        aliases: &["rgb palette nearest"],
    }
    "data.raster_rows_from_stride@0.1.0" => "raster_rows_from_stride.rs" {
        binding: stringify!(use app_components::raster_rows_from_stride::raster_rows_from_stride;),
        interface: "raster_rows_from_stride(bytes: &[u8], height: usize, payload_width: usize, stride: usize) -> Option<Vec<&[u8]>>",
        name: "Raster rows from stride",
        purpose: "Borrow image row payloads from a byte buffer containing stride padding.",
        assumption: "Stride must be at least payload width and the byte buffer must contain exactly stride times height bytes.",
        example: "raster_rows_from_stride(&bytes, height, payload_width, stride)",
        requires: &[],
        aliases: &["raster rows from stride"],
    }
    "data.raster_rows_to_stride@0.1.0" => "raster_rows_to_stride.rs" {
        binding: stringify!(use app_components::raster_rows_to_stride::raster_rows_to_stride;),
        interface: "raster_rows_to_stride(rows: &[&[u8]], payload_width: usize, stride: usize, padding: u8) -> Option<Vec<u8>>",
        name: "Raster rows to stride",
        purpose: "Build a padded row-stride raster buffer from equal-width row payloads.",
        assumption: "Stride must be at least payload width and all row payloads must match width; unused bytes receive the supplied padding value.",
        example: "raster_rows_to_stride(&rows, payload_width, stride, padding)",
        requires: &[],
        aliases: &["raster rows to stride"],
    }
    "data.raster_histogram_u8@0.1.0" => "raster_histogram_u8.rs" {
        binding: stringify!(use app_components::raster_histogram_u8::raster_histogram_u8;),
        interface: "raster_histogram_u8(pixels: &[u8]) -> [u64; 256]",
        name: "Raster histogram u8",
        purpose: "Count occurrences of each possible intensity in a byte-valued raster.",
        assumption: "Each input byte represents one scalar intensity; all 256 bins remain present.",
        example: "raster_histogram_u8(&pixels)",
        requires: &[],
        aliases: &["raster histogram u8"],
    }
}

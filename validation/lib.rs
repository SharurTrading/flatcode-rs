//! Properties of the actual catalog sources, isolated from application dependencies.
#![cfg(test)]

#[path = "../catalog/rust/data/numeric/fixed/add_band_charge.rs"]
mod add_band_charge;
#[path = "../catalog/rust/data/numeric/integer/align_up_checked.rs"]
mod align_up_checked;
mod amounts;
#[path = "../catalog/rust/backend/buffering/queues/batch_buffer.rs"]
mod batch_buffer;
#[path = "../catalog/rust/storage/layout/planning/block_padding_length.rs"]
mod block_padding_length;
#[path = "../catalog/rust/backend/buffering/queues/bounded_queue.rs"]
mod bounded_queue;
mod calendar;
#[path = "../catalog/rust/data/time/civil/calendar_month_span.rs"]
mod calendar_month_span;
#[path = "../catalog/rust/data/numeric/integer/ceil_product_ratio.rs"]
mod ceil_product_ratio;
#[path = "../catalog/rust/data/layout/viewport/center_content_span.rs"]
mod center_content_span;
#[path = "../catalog/rust/data/geometry/grid/chebyshev_distance.rs"]
mod chebyshev_distance;
#[path = "../catalog/rust/data/numeric/integer/checked_lcm.rs"]
mod checked_lcm;
#[path = "../catalog/rust/data/numeric/integer/checked_power_with_limit.rs"]
mod checked_power_with_limit;
#[path = "../catalog/rust/data/windows/partitioning/chunk_ranges.rs"]
mod chunk_ranges;
#[path = "../catalog/rust/data/intervals/operations/clip_intervals.rs"]
mod clip_intervals;
#[path = "../catalog/rust/data/intervals/occupancy/conflict_pairs.rs"]
mod conflict_pairs;
#[path = "../catalog/rust/data/graphs/cycles/cycle_members.rs"]
mod cycle_members;
#[path = "../catalog/rust/data/text/formats/decode_json_pointer_token.rs"]
mod decode_json_pointer_token;
#[path = "../catalog/rust/data/text/formats/encode_json_pointer_token.rs"]
mod encode_json_pointer_token;
#[path = "../catalog/rust/data/time/civil/epoch_days_gregorian_date.rs"]
mod epoch_days_gregorian_date;
#[path = "../catalog/rust/data/numeric/integer/euclidean_gcd.rs"]
mod euclidean_gcd;
#[path = "../catalog/rust/storage/layout/planning/file_part_span.rs"]
mod file_part_span;
#[path = "../catalog/rust/data/layout/viewport/fit_grid_cell_widths.rs"]
mod fit_grid_cell_widths;
#[path = "../catalog/rust/data/layout/viewport/fit_grid_columns.rs"]
mod fit_grid_columns;
#[path = "../catalog/rust/data/time/civil/gregorian_date_epoch_days.rs"]
mod gregorian_date_epoch_days;
#[path = "../catalog/rust/data/time/civil/gregorian_date_from_week.rs"]
mod gregorian_date_from_week;
#[path = "../catalog/rust/data/time/civil/gregorian_days_in_month.rs"]
mod gregorian_days_in_month;
#[path = "../catalog/rust/data/time/civil/gregorian_ordinal_day.rs"]
mod gregorian_ordinal_day;
#[path = "../catalog/rust/data/time/civil/gregorian_week_date.rs"]
mod gregorian_week_date;
#[path = "../catalog/rust/data/geometry/grid/grid_index.rs"]
mod grid_index;
#[path = "../catalog/rust/data/numeric/fixed/interpolate_integer_endpoints.rs"]
mod interpolate_integer_endpoints;
#[path = "../catalog/rust/backend/scheduling/policy/jittered_delay.rs"]
mod jittered_delay;
#[path = "../catalog/rust/backend/scheduling/placement/job_slack.rs"]
mod job_slack;
#[path = "../catalog/rust/data/records/resolution/last_revision.rs"]
mod last_revision;
#[path = "../catalog/rust/data/records/revisions/latest_by_key.rs"]
mod latest_by_key;
mod layout;
#[path = "../catalog/rust/search/sorted_slice/bounds/lower_bound.rs"]
mod lower_bound;
#[path = "../catalog/rust/data/geometry/grid/manhattan_distance.rs"]
mod manhattan_distance;
mod media;
#[path = "../catalog/rust/data/intervals/coverage/merge_ranges.rs"]
mod merge_ranges;
#[path = "../catalog/rust/data/time/civil/month_offset.rs"]
mod month_offset;
#[path = "../catalog/rust/backend/scheduling/policy/next_periodic_tick.rs"]
mod next_periodic_tick;
#[path = "../catalog/rust/data/text/formats/normalize_newlines.rs"]
mod normalize_newlines;
#[path = "../catalog/rust/data/intervals/occupancy/occupancy_profile.rs"]
mod occupancy_profile;
#[path = "../catalog/rust/data/time/civil/ordinal_to_month_day.rs"]
mod ordinal_to_month_day;
#[path = "../catalog/rust/data/ranking/pages/page_range.rs"]
mod page_range;
#[path = "../catalog/rust/data/text/formats/parse_json_pointer.rs"]
mod parse_json_pointer;
#[path = "../catalog/rust/data/media/audio/pcm_decode_i24_le.rs"]
mod pcm_decode_i24_le;
#[path = "../catalog/rust/data/media/audio/pcm_encode_i24_le.rs"]
mod pcm_encode_i24_le;
#[path = "../catalog/rust/data/media/audio/pcm_frame_count.rs"]
mod pcm_frame_count;
#[path = "../catalog/rust/data/intervals/occupancy/peak_occupancy.rs"]
mod peak_occupancy;
#[path = "../catalog/rust/data/media/raster/premultiply_rgba.rs"]
mod premultiply_rgba;
#[path = "../catalog/rust/data/ranking/pages/ranked_page.rs"]
mod ranked_page;
#[path = "../catalog/rust/search/records/indexing/record_index.rs"]
mod record_index;
mod records;
#[path = "../catalog/rust/data/numeric/fixed/rescale_range.rs"]
mod rescale_range;
#[path = "../catalog/rust/data/graphs/dependencies/reverse_dependencies.rs"]
mod reverse_dependencies;
#[path = "../catalog/rust/data/media/raster/rgb_luma_bt601.rs"]
mod rgb_luma_bt601;
#[path = "../catalog/rust/data/media/raster/rgba_over_opaque.rs"]
mod rgba_over_opaque;
#[path = "../catalog/rust/backend/buffering/queues/ring_buffer.rs"]
mod ring_buffer;
#[path = "../catalog/rust/data/numeric/integer/round_ratio_half_even.rs"]
mod round_ratio_half_even;
#[path = "../catalog/rust/data/layout/viewport/row_at_height.rs"]
mod row_at_height;
#[path = "../catalog/rust/search/text/indexing/search_page.rs"]
mod search_page;
#[path = "../catalog/rust/data/numeric/integer/signed_floor_division.rs"]
mod signed_floor_division;
#[path = "../catalog/rust/data/windows/partitioning/sliding_ranges.rs"]
mod sliding_ranges;
#[path = "../catalog/rust/data/time/civil/split_epoch_seconds.rs"]
mod split_epoch_seconds;
#[path = "../catalog/rust/data/layout/viewport/split_panel_widths.rs"]
mod split_panel_widths;
mod state;
#[path = "../catalog/rust/data/media/audio/stereo_pcm_to_mono.rs"]
mod stereo_pcm_to_mono;
mod storage;
#[path = "../catalog/rust/data/graphs/cycles/strong_components.rs"]
mod strong_components;
mod symbolic;
#[path = "../catalog/rust/storage/layout/planning/take_length_prefixed_record.rs"]
mod take_length_prefixed_record;
#[path = "../catalog/rust/search/text/terms/term_locations.rs"]
mod term_locations;
#[path = "../catalog/rust/search/text/indexing/term_postings.rs"]
mod term_postings;
#[path = "../catalog/rust/search/text/indexing/term_scores.rs"]
mod term_scores;
#[path = "../catalog/rust/search/text/terms/term_spans.rs"]
mod term_spans;
#[path = "../catalog/rust/backend/time/events/time_window.rs"]
mod time_window;
#[path = "../catalog/rust/data/ranking/selection/top_k.rs"]
mod top_k;
#[path = "../catalog/rust/data/text/structured/truncate_utf8_bytes.rs"]
mod truncate_utf8_bytes;
#[path = "../catalog/rust/data/media/raster/unpremultiply_rgba.rs"]
mod unpremultiply_rgba;
#[path = "../catalog/rust/data/time/civil/utc_offset_epoch_seconds.rs"]
mod utc_offset_epoch_seconds;
#[path = "../catalog/rust/data/text/structured/utf16_offset_to_byte.rs"]
mod utf16_offset_to_byte;
#[path = "../catalog/rust/data/layout/viewport/variable_row_offsets.rs"]
mod variable_row_offsets;
#[path = "../catalog/rust/data/layout/viewport/visible_row_range.rs"]
mod visible_row_range;
#[path = "../catalog/rust/data/time/civil/weekday_from_epoch_days.rs"]
mod weekday_from_epoch_days;
#[path = "../catalog/rust/data/time/civil/weekday_nth_in_month.rs"]
mod weekday_nth_in_month;
#[path = "../catalog/rust/data/time/civil/weekday_occurrences_in_span.rs"]
mod weekday_occurrences_in_span;
#[path = "../catalog/rust/data/geometry/grid/wrap_grid_point.rs"]
mod wrap_grid_point;

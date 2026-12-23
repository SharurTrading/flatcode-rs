modules! {
    "data.stereo_pcm_to_mono@0.1.0" => "stereo_pcm_to_mono.rs" {
        binding: stringify!(use app_components::stereo_pcm_to_mono::stereo_pcm_to_mono;),
        interface: "stereo_pcm_to_mono(samples: &[[i16; 2]]) -> Vec<i16>",
        name: "Stereo PCM to mono",
        purpose: "Mix signed stereo PCM frames into mono using the mean of the two channels.",
        assumption: "Channels use identical i16 sample scales; odd sums truncate toward zero.",
        example: "stereo_pcm_to_mono(&samples)",
        requires: &[],
        aliases: &["stereo pcm to mono"],
    }
    "data.pcm_frame_count@0.1.0" => "pcm_frame_count.rs" {
        proof: ("pcm_frame_count.verus", "frame-count quotient when successful and rejection of overflowing frame widths"),
        binding: stringify!(use app_components::pcm_frame_count::pcm_frame_count;),
        interface: "pcm_frame_count(bytes: usize, channels: std::num::NonZeroUsize, bytes_per_sample: std::num::NonZeroUsize) -> Option<usize>",
        name: "PCM frame count",
        purpose: "Determine the number of complete interleaved PCM frames encoded by a byte count.",
        assumption: "Every sample uses a fixed positive byte width; partial final frames and overflowing frame width are rejected.",
        example: "pcm_frame_count(bytes, channels, bytes_per_sample)",
        requires: &[],
        aliases: &["pcm frame count"],
    }
    "data.pcm_decode_i24_le@0.1.0" => "pcm_decode_i24_le.rs" {
        binding: stringify!(use app_components::pcm_decode_i24_le::pcm_decode_i24_le;),
        interface: "pcm_decode_i24_le(bytes: &[u8]) -> Option<Vec<i32>>",
        name: "PCM decode i24 le",
        purpose: "Decode packed little-endian signed 24-bit PCM samples with correct sign extension.",
        assumption: "Input length must be divisible by three bytes.",
        example: "pcm_decode_i24_le(&bytes)",
        requires: &[],
        aliases: &["pcm decode i24 le"],
    }
    "data.pcm_encode_i24_le@0.1.0" => "pcm_encode_i24_le.rs" {
        binding: stringify!(use app_components::pcm_encode_i24_le::pcm_encode_i24_le;),
        interface: "pcm_encode_i24_le(samples: &[i32]) -> Option<Vec<u8>>",
        name: "PCM encode i24 le",
        purpose: "Encode signed 32-bit values into range-checked packed little-endian 24-bit PCM.",
        assumption: "Every sample must lie in -8388608..=8388607, otherwise the buffer is rejected.",
        example: "pcm_encode_i24_le(&samples)",
        requires: &[],
        aliases: &["pcm encode i24 le"],
    }
}
